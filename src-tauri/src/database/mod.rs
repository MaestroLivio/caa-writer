//! Database locale SQLite con FTS5.
//!
//! Scelte:
//! - SQLite compilato staticamente (`rusqlite/bundled`) → nessuna dipendenza
//!   dal sistema, FTS5 disponibile su Windows/macOS senza installazioni.
//! - I metadati dei simboli sono ricercabili senza caricare le immagini:
//!   l'SVG è in `symbol_assets` e viene letto solo quando serve.
//! - Le migrazioni sono versionate e applicate in ordine.

pub mod migrations;
pub mod seed;

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension, Row};
use thiserror::Error;

use crate::model::{
    AttributionEntry, LibraryStats, PackInfo, Preference, SearchResultPage, UnitModifiers,
};
use crate::util::now_iso;

pub use seed::{seed_core_pack, SeedStats};

#[derive(Debug, Error)]
pub enum DbError {
    #[error("errore database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("{0}")]
    Other(String),
}

impl From<DbError> for String {
    fn from(value: DbError) -> Self {
        value.to_string()
    }
}

pub type DbResult<T> = Result<T, DbError>;

#[derive(Debug, Clone, Default)]
pub struct SymbolFilters {
    pub pack_id: Option<String>,
    pub commercial_only: bool,
    /// Limita ai pittogrammi di una collezione personale.
    pub collection_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SymbolRecord {
    pub id: String,
    pub concept_id: Option<String>,
    pub pack_id: String,
    pub pack_name: String,
    pub label: String,
    pub meaning: Option<String>,
    pub format: String,
    pub license: String,
    pub license_url: Option<String>,
    pub source_url: Option<String>,
    pub author: Option<String>,
    pub commercial_ok: bool,
    pub status: String,
    pub svg: Option<String>,
    /// PNG/JPEG/WebP come data URL, letto dal file originale o dall'asset
    /// importato. I pittogrammi raster non vengono più avvolti in un SVG.
    pub image: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConceptRecord {
    pub id: String,
    pub label: String,
    pub meaning: String,
    pub category: String,
    pub broader: Option<String>,
}

/// Scelta di un pittogramma per una singola occorrenza. `surface` è la parola
/// per cui la scelta è stata fatta; `symbol_label` serve alle righe create
/// prima della migrazione 6, che non hanno la superficie.
#[derive(Debug, Clone)]
pub struct DocumentOverride {
    pub symbol_id: Option<String>,
    pub concept_id: Option<String>,
    pub surface: Option<String>,
    pub symbol_label: Option<String>,
}

/// Compone un percorso relativo separato da `/` usando il separatore nativo.
///
/// `Path::join` con una stringa che contiene `/` produce percorsi misti su
/// Windows (`assets\arasaac/picto.png`): il file si trova, ma il percorso
/// salvato nel database non è più confrontabile. `..` viene ignorato per non
/// uscire dalla cartella di base.
fn join_relative(base: &Path, relative: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for part in relative.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            continue;
        }
        out.push(part);
    }
    out
}

pub struct Database {
    conn: Connection,
}

const SYMBOL_SELECT: &str = "SELECT s.id, s.concept_id, s.pack_id, p.name, s.label, s.meaning, s.format,
        s.license, s.license_url, s.source_url, s.author, p.commercial_ok, s.status,
        (SELECT a.data FROM symbol_assets a WHERE a.symbol_id = s.id ORDER BY a.id LIMIT 1),
        (SELECT a.path FROM symbol_assets a WHERE a.symbol_id = s.id ORDER BY a.id LIMIT 1),
        s.data_path
     FROM symbols s JOIN symbol_packs p ON p.id = s.pack_id ";

/// Legge e sanifica un SVG di pacchetto, tenendolo in una cache condivisa:
/// le alternative vengono richieste molte volte mentre si scrive, e senza
/// cache ogni parola rileggerebbe decine di file da disco.
/// Legge un'immagine raster e la restituisce come data URL (`data:image/png;
/// base64,...`). È il percorso diretto dei pittogrammi ARASAAC e degli
/// import: nessun wrapper SVG. La cache evita di rileggere e ricodificare lo
/// stesso file decine di volte mentre si digita.
fn image_from_file(path: &str) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    const CAPACITY: usize = 256;
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(value) = guard.get(path) {
            return value.clone();
        }
    }
    let value = std::fs::read(path).ok().and_then(|bytes| {
        crate::pictogram_import::image_data_url(&bytes).ok()
    });
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= CAPACITY {
            guard.clear();
        }
        guard.insert(path.to_string(), value.clone());
    }
    value
}

fn svg_from_file(path: &str) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    // Mappa semplice, senza ordinamento: la cache LRU generica costa una
    // scansione lineare per accesso, inaccettabile quando le alternative
    // chiedono decine di simboli per parola. Al limite si svuota.
    const CAPACITY: usize = 512;
    static CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(value) = guard.get(path) {
            return value.clone();
        }
    }
    let value = std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| crate::asset_manager::svg::sanitize(&raw, 512 * 1024).ok())
        .map(|out| out.svg);
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= CAPACITY {
            guard.clear();
        }
        guard.insert(path.to_string(), value.clone());
    }
    value
}

impl Database {
    /// Rimuove il vecchio repertorio interno, sostituendo le associazioni
    /// salvate con ARASAAC/Global Symbols dello stesso concetto quando esistono.
    pub fn remove_legacy_core_symbols(&mut self) -> DbResult<usize> {
        let tx = self.conn_mut().transaction()?;
        tx.execute(
            "UPDATE document_overrides
             SET symbol_id = (
                 SELECT replacement.id FROM symbols old
                 JOIN symbols replacement ON replacement.concept_id = old.concept_id
                 WHERE old.id = document_overrides.symbol_id
                   AND old.pack_id = 'core'
                   AND replacement.pack_id IN ('arasaac', 'globalsymbols')
                   AND replacement.hide = 0
                 ORDER BY CASE replacement.pack_id WHEN 'arasaac' THEN 0 ELSE 1 END, replacement.id
                 LIMIT 1
             ),
             locked = CASE WHEN EXISTS (
                 SELECT 1 FROM symbols old
                 JOIN symbols replacement ON replacement.concept_id = old.concept_id
                 WHERE old.id = document_overrides.symbol_id
                   AND old.pack_id = 'core'
                   AND replacement.pack_id IN ('arasaac', 'globalsymbols')
                   AND replacement.hide = 0
             ) THEN locked ELSE 0 END
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')",
            [],
        )?;
        tx.execute(
            "UPDATE symbol_preferences
             SET symbol_id = (
                 SELECT replacement.id FROM symbols old
                 JOIN symbols replacement ON replacement.concept_id = old.concept_id
                 WHERE old.id = symbol_preferences.symbol_id
                   AND old.pack_id = 'core'
                   AND replacement.pack_id IN ('arasaac', 'globalsymbols')
                   AND replacement.hide = 0
                 ORDER BY CASE replacement.pack_id WHEN 'arasaac' THEN 0 ELSE 1 END, replacement.id
                 LIMIT 1
             )
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')
               AND EXISTS (
                 SELECT 1 FROM symbols old
                 JOIN symbols replacement ON replacement.concept_id = old.concept_id
                 WHERE old.id = symbol_preferences.symbol_id
                   AND old.pack_id = 'core'
                   AND replacement.pack_id IN ('arasaac', 'globalsymbols')
                   AND replacement.hide = 0
               )",
            [],
        )?;
        tx.execute(
            "DELETE FROM symbol_preferences
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')",
            [],
        )?;
        let removed = tx.execute(
            "DELETE FROM symbol_fts
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')",
            [],
        )?;
        tx.execute(
            "DELETE FROM symbol_assets
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')",
            [],
        )?;
        tx.execute(
            "DELETE FROM symbol_licenses
             WHERE symbol_id IN (SELECT id FROM symbols WHERE pack_id = 'core')",
            [],
        )?;
        tx.execute("DELETE FROM symbols WHERE pack_id = 'core'", [])?;
        tx.execute("DELETE FROM symbol_packs WHERE id = 'core'", [])?;
        tx.commit()?;
        Ok(removed)
    }

    pub fn open(path: &Path) -> DbResult<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "temp_store", "MEMORY")?;
        let db = Self { conn };
        Ok(db)
    }

    pub fn open_memory() -> DbResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn })
    }

    pub fn migrate(&mut self) -> DbResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at TEXT NOT NULL
            );",
        )?;
        for migration in migrations::MIGRATIONS {
            let applied: Option<i64> = self
                .conn
                .query_row(
                    "SELECT version FROM schema_migrations WHERE version = ?1",
                    params![migration.version],
                    |row| row.get(0),
                )
                .optional()?;
            if applied.is_some() {
                continue;
            }
            let tx = self.conn.transaction()?;
            tx.execute_batch(migration.sql)?;
            tx.execute(
                "INSERT INTO schema_migrations(version, name, applied_at) VALUES (?1, ?2, ?3)",
                params![migration.version, migration.name, now_iso()],
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> DbResult<i64> {
        let version: Option<i64> = self
            .conn
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();
        Ok(version.unwrap_or(0))
    }

    fn map_symbol(row: &Row<'_>) -> rusqlite::Result<SymbolRecord> {
        let format: String = row.get(6)?;
        let stored: Option<String> = row.get(13)?;
        let path: Option<String> = row.get(14)?;
        let data_path: Option<String> = row.get(15)?;
        // I simboli vettoriali vengono sanificati; i raster restano immagini
        // e vengono restituiti come data URL. `data_path` (colonna del simbolo)
        // è il ripiego per le importazioni precedenti, che salvavano l'anteprima
        // in `symbol_assets` e il file originale solo qui.
        let (svg, image) = if format.eq_ignore_ascii_case("svg") {
            (
                stored.or_else(|| {
                    path.as_deref()
                        .or(data_path.as_deref())
                        .and_then(svg_from_file)
                }),
                None,
            )
        } else {
            (
                None,
                path.as_deref()
                    .or(data_path.as_deref())
                    .and_then(image_from_file),
            )
        };
        Ok(SymbolRecord {
            id: row.get(0)?,
            concept_id: row.get(1)?,
            pack_id: row.get(2)?,
            pack_name: row.get(3)?,
            label: row.get(4)?,
            meaning: row.get(5)?,
            format: row.get(6)?,
            license: row.get(7)?,
            license_url: row.get(8)?,
            source_url: row.get(9)?,
            author: row.get(10)?,
            commercial_ok: row.get::<_, i64>(11)? != 0,
            status: row.get(12)?,
            svg,
            image,
        })
    }

    /// Ripara i percorsi degli asset dopo uno spostamento dell'app o un
    /// aggiornamento che ha cambiato la cartella risorse. Senza questo, i
    /// simboli su disco risultano illeggibili e l'editor può bloccarsi.
    /// I percorsi possono essere di un altro sistema operativo (il database
    /// può arrivare da macOS su Windows o viceversa): i separatori vengono
    /// normalizzati e il percorso viene riancorato per nome del file.
    pub fn repair_asset_paths(
        &mut self,
        resources_dir: &Path,
        assets_dir: &Path,
    ) -> DbResult<usize> {
        let rows: Vec<(i64, String, String)> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, symbol_id, path FROM symbol_assets
                 WHERE storage = 'file' AND path IS NOT NULL",
            )?;
            let mapped = stmt.query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row?);
            }
            out
        };
        let mut updates: Vec<(i64, String, String)> = Vec::new();
        for (id, symbol_id, path) in rows {
            if Path::new(&path).exists() {
                continue;
            }
            let normalized = path.replace('\\', "/");
            let candidate = if let Some(index) = normalized.find("symbol-packs/") {
                join_relative(resources_dir, &normalized[index..])
            } else if let Some(index) = normalized.find("assets/") {
                join_relative(assets_dir, &normalized[index + "assets/".len()..])
            } else if Path::new(&path).is_relative() {
                resources_dir.join(&path)
            } else {
                continue;
            };
            if candidate.exists() {
                updates.push((id, symbol_id, candidate.to_string_lossy().to_string()));
            }
        }
        if updates.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction()?;
        for (id, symbol_id, path) in &updates {
            tx.execute(
                "UPDATE symbol_assets SET path = ?1 WHERE id = ?2",
                params![path, id],
            )?;
            tx.execute(
                "UPDATE symbols SET data_path = ?1 WHERE id = ?2",
                params![path, symbol_id],
            )?;
        }
        tx.commit()?;
        Ok(updates.len())
    }

    pub fn symbols_for_concept(
        &self,
        concept_id: &str,
        filters: &SymbolFilters,
    ) -> DbResult<Vec<SymbolRecord>> {
        let sql = format!(
            "{SYMBOL_SELECT}
             WHERE s.concept_id = ?1 AND s.hide = 0
               AND (?2 IS NULL OR s.pack_id = ?2)
               AND (?3 = 0 OR p.commercial_ok = 1)
             ORDER BY CASE s.pack_id WHEN 'arasaac' THEN 0 WHEN 'globalsymbols' THEN 1 WHEN 'personal' THEN 2 WHEN 'core' THEN 3 ELSE 4 END,
                      CASE s.status WHEN 'approved' THEN 0 ELSE 1 END, s.id
             LIMIT 24"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(
            params![concept_id, filters.pack_id, filters.commercial_only as i64],
            Self::map_symbol,
        )?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Simbolo con etichetta o parola chiave esattamente uguale al termine.
    /// Serve alle parole fuori lessico salvate dalle API: senza questo
    /// controllo la rianalisi cancellava il pittogramma appena inserito.
    pub fn symbol_by_label(
        &self,
        label: &str,
        filters: &SymbolFilters,
    ) -> DbResult<Option<SymbolRecord>> {
        let needle = label.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(None);
        }
        let sql = format!(
            "{SYMBOL_SELECT}
             WHERE s.hide = 0
               AND (lower(trim(s.label)) = ?1
                    OR EXISTS (SELECT 1 FROM symbol_keywords k
                               WHERE k.symbol_id = s.id AND lower(trim(k.term)) = ?1))
               AND (?2 IS NULL OR s.pack_id = ?2)
               AND (?3 = 0 OR p.commercial_ok = 1)
             ORDER BY CASE s.pack_id WHEN 'arasaac' THEN 0 WHEN 'globalsymbols' THEN 1 WHEN 'personal' THEN 2 WHEN 'core' THEN 3 ELSE 4 END,
                      CASE s.status WHEN 'approved' THEN 0 ELSE 1 END, s.id
             LIMIT 1"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query_map(
            params![needle, filters.pack_id, filters.commercial_only as i64],
            Self::map_symbol,
        )?;
        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    pub fn symbol_by_id(&self, symbol_id: &str) -> DbResult<Option<SymbolRecord>> {
        let sql = format!("{SYMBOL_SELECT} WHERE s.id = ?1");
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query_map(params![symbol_id], Self::map_symbol)?;
        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    /// Ricerca testuale: FTS5 per i termini, con ripiego su LIKE.
    pub fn search_symbols(
        &self,
        query: &str,
        limit: u32,
        offset: u32,
        filters: &SymbolFilters,
    ) -> DbResult<SearchResultPage> {
        let limit = limit.clamp(1, 200);
        let trimmed = query.trim();
        let clause = self.global_symbols_clause();
        if trimmed.is_empty() {
            let count_sql = format!(
                "SELECT COUNT(*) FROM symbols s JOIN symbol_packs p ON p.id = s.pack_id
                 WHERE s.hide = 0{clause}
                   AND (?1 IS NULL OR s.pack_id = ?1)
                   AND (?2 = 0 OR p.commercial_ok = 1)
                   AND (?3 IS NULL OR s.collection_id = ?3)"
            );
            let total: i64 = self.conn.query_row(
                &count_sql,
                params![
                    filters.pack_id,
                    filters.commercial_only as i64,
                    filters.collection_id
                ],
                |row| row.get(0),
            )?;
            let sql = format!(
                "{SYMBOL_SELECT} WHERE s.hide = 0{clause} AND (?1 IS NULL OR s.pack_id = ?1)
                 AND (?2 = 0 OR p.commercial_ok = 1)
                 AND (?3 IS NULL OR s.collection_id = ?3)
                 ORDER BY CASE s.pack_id WHEN 'arasaac' THEN 0 WHEN 'globalsymbols' THEN 1 WHEN 'personal' THEN 2 WHEN 'core' THEN 3 ELSE 4 END,
                          s.concept_id, s.id LIMIT ?4 OFFSET ?5"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![
                    filters.pack_id,
                    filters.commercial_only as i64,
                    filters.collection_id,
                    limit,
                    offset
                ],
                Self::map_symbol,
            )?;
            let mut items = Vec::new();
            for row in rows {
                items.push(crate::asset_manager::alternative_from_record(&row?));
            }
            return Ok(SearchResultPage {
                items,
                total,
                page: offset / limit,
                page_size: limit,
            });
        }

        let match_query = fts_query(trimmed);
        if !match_query.is_empty() {
            let sql = format!(
                "{SYMBOL_SELECT} JOIN symbol_fts f ON f.symbol_id = s.id
                 WHERE symbol_fts MATCH ?1 AND s.hide = 0{clause}
                   AND (?2 IS NULL OR s.pack_id = ?2)
                   AND (?3 = 0 OR p.commercial_ok = 1)
                   AND (?4 IS NULL OR s.collection_id = ?4)
                 ORDER BY CASE WHEN lower(trim(s.label)) = ?7 THEN 0 ELSE 1 END,
                          CASE s.pack_id WHEN 'arasaac' THEN 0 WHEN 'globalsymbols' THEN 1 WHEN 'personal' THEN 2 WHEN 'core' THEN 3 ELSE 4 END,
                          bm25(symbol_fts), s.id LIMIT ?5 OFFSET ?6"
            );
            if let Ok(mut stmt) = self.conn.prepare(&sql) {
                let rows = stmt.query_map(
                    params![
                        match_query,
                        filters.pack_id,
                        filters.commercial_only as i64,
                        filters.collection_id,
                        limit,
                        offset,
                        trimmed.to_lowercase()
                    ],
                    Self::map_symbol,
                );
                if let Ok(rows) = rows {
                    let mut items = Vec::new();
                    let mut failed = false;
                    for row in rows {
                        match row {
                            Ok(record) => items.push(crate::asset_manager::alternative_from_record(&record)),
                            Err(_) => {
                                failed = true;
                                break;
                            }
                        }
                    }
                    if !failed && !items.is_empty() {
                        let total = self.count_search(&match_query, filters).unwrap_or(items.len() as i64);
                        return Ok(SearchResultPage {
                            items,
                            total,
                            page: offset / limit,
                            page_size: limit,
                        });
                    }
                }
            }
        }

        // Ripiego LIKE: parole non indicizzate o forme parziali.
        let like = format!("%{}%", trimmed.to_lowercase());
        let sql = format!(
            "{SYMBOL_SELECT} WHERE s.hide = 0{clause} AND (lower(s.label) LIKE ?1 OR lower(IFNULL(s.meaning,'')) LIKE ?1)
             AND (?2 IS NULL OR s.pack_id = ?2) AND (?3 = 0 OR p.commercial_ok = 1)
             AND (?4 IS NULL OR s.collection_id = ?4)
             ORDER BY CASE s.pack_id WHEN 'arasaac' THEN 0 WHEN 'globalsymbols' THEN 1 WHEN 'personal' THEN 2 WHEN 'core' THEN 3 ELSE 4 END,
                      length(s.label), s.id LIMIT ?5 OFFSET ?6"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(
            params![
                like,
                filters.pack_id,
                filters.commercial_only as i64,
                filters.collection_id,
                limit,
                offset
            ],
            Self::map_symbol,
        )?;
        let mut items = Vec::new();
        for row in rows {
            items.push(crate::asset_manager::alternative_from_record(&row?));
        }
        let total = items.len() as i64;
        Ok(SearchResultPage {
            items,
            total,
            page: offset / limit,
            page_size: limit,
        })
    }

    fn count_search(&self, match_query: &str, filters: &SymbolFilters) -> DbResult<i64> {
        let clause = self.global_symbols_clause();
        let sql = format!(
            "SELECT COUNT(*) FROM symbol_fts f
                   JOIN symbols s ON s.id = f.symbol_id
                   JOIN symbol_packs p ON p.id = s.pack_id
                   WHERE symbol_fts MATCH ?1 AND s.hide = 0{clause}
                     AND (?2 IS NULL OR s.pack_id = ?2)
                     AND (?3 = 0 OR p.commercial_ok = 1)
                     AND (?4 IS NULL OR s.collection_id = ?4)"
        );
        let count: i64 = self.conn.query_row(
            &sql,
            params![
                match_query,
                filters.pack_id,
                filters.commercial_only as i64,
                filters.collection_id
            ],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn concept(&self, concept_id: &str) -> DbResult<Option<ConceptRecord>> {
        let record = self
            .conn
            .query_row(
                "SELECT id, label, meaning, category, broader FROM concepts WHERE id = ?1",
                params![concept_id],
                |row| {
                    Ok(ConceptRecord {
                        id: row.get(0)?,
                        label: row.get(1)?,
                        meaning: row.get(2)?,
                        category: row.get(3)?,
                        broader: row.get(4)?,
                    })
                },
            )
            .optional()?;
        Ok(record)
    }

    pub fn broader_of(&self, concept_id: &str) -> DbResult<Option<String>> {
        let broader: Option<Option<String>> = self
            .conn
            .query_row(
                "SELECT broader FROM concepts WHERE id = ?1",
                params![concept_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(broader.flatten())
    }

    pub fn equivalent_concepts(&self, concept_id: &str, limit: u32) -> DbResult<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT to_concept FROM semantic_relations
             WHERE from_concept = ?1 AND kind = 'equivalent'
             ORDER BY weight DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![concept_id, limit], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn related_concepts(&self, concept_id: &str, limit: u32) -> DbResult<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT to_concept FROM semantic_relations
             WHERE from_concept = ?1 AND kind = 'related'
             ORDER BY weight DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![concept_id, limit], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Preferenza salvata: scope `document` usa `unit_key`, gli altri il lemma.
    pub fn preference(
        &self,
        scope: &str,
        lemma: &str,
        context_key: &str,
    ) -> DbResult<Option<Preference>> {
        let record = self
            .conn
            .query_row(
                "SELECT scope, lemma, context_key, symbol_id, concept_id, locked, created_at
                 FROM symbol_preferences
                 WHERE scope = ?1 AND lemma = ?2 AND IFNULL(context_key, '') = ?3
                 LIMIT 1",
                params![scope, lemma, context_key],
                |row| {
                    Ok(Preference {
                        scope: row.get(0)?,
                        lemma: row.get(1)?,
                        context_key: row.get(2)?,
                        symbol_id: row.get(3)?,
                        concept_id: row.get(4)?,
                        locked: row.get::<_, i64>(5)? != 0,
                        created_at: row.get(6)?,
                    })
                },
            )
            .optional()?;
        Ok(record)
    }

    pub fn upsert_preference(&self, pref: &Preference) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO symbol_preferences(scope, lemma, context_key, symbol_id, concept_id, locked, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(scope, lemma, IFNULL(context_key, '')) DO UPDATE SET
                symbol_id = excluded.symbol_id,
                concept_id = excluded.concept_id,
                locked = excluded.locked,
                created_at = excluded.created_at",
            params![
                pref.scope,
                pref.lemma,
                pref.context_key,
                pref.symbol_id,
                pref.concept_id,
                pref.locked as i64,
                pref.created_at
            ],
        )?;
        Ok(())
    }

    pub fn delete_preference(&self, scope: &str, lemma: &str, context_key: &str) -> DbResult<()> {
        self.conn.execute(
            "DELETE FROM symbol_preferences WHERE scope = ?1 AND lemma = ?2 AND IFNULL(context_key,'') = ?3",
            params![scope, lemma, context_key],
        )?;
        Ok(())
    }

    pub fn list_preferences(&self) -> DbResult<Vec<Preference>> {
        let mut stmt = self.conn.prepare(
            "SELECT scope, lemma, context_key, symbol_id, concept_id, locked, created_at
             FROM symbol_preferences ORDER BY scope, lemma",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Preference {
                scope: row.get(0)?,
                lemma: row.get(1)?,
                context_key: row.get(2)?,
                symbol_id: row.get(3)?,
                concept_id: row.get(4)?,
                locked: row.get::<_, i64>(5)? != 0,
                created_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn document_override(
        &self,
        doc_key: &str,
        unit_key: &str,
    ) -> DbResult<Option<DocumentOverride>> {
        let record = self
            .conn
            .query_row(
                "SELECT o.symbol_id, o.concept_id, o.surface, s.label
                 FROM document_overrides o
                 LEFT JOIN symbols s ON s.id = o.symbol_id
                 WHERE o.doc_key = ?1 AND o.unit_key = ?2 AND o.locked = 1",
                params![doc_key, unit_key],
                |row| {
                    Ok(DocumentOverride {
                        symbol_id: row.get(0)?,
                        concept_id: row.get(1)?,
                        surface: row.get(2)?,
                        symbol_label: row.get(3)?,
                    })
                },
            )
            .optional()?;
        Ok(record)
    }

    pub fn set_document_override(
        &self,
        doc_key: &str,
        unit_key: &str,
        symbol_id: Option<&str>,
        concept_id: Option<&str>,
        surface: Option<&str>,
    ) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO document_overrides(doc_key, unit_key, symbol_id, concept_id, surface, locked, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)
             ON CONFLICT(doc_key, unit_key) DO UPDATE SET
                symbol_id = excluded.symbol_id,
                concept_id = excluded.concept_id,
                surface = COALESCE(excluded.surface, document_overrides.surface),
                locked = 1,
                updated_at = excluded.updated_at",
            params![doc_key, unit_key, symbol_id, concept_id, surface, now_iso()],
        )?;
        Ok(())
    }


    /// Stato dell'unità indipendente dalla scelta del simbolo: visibilità,
    /// blocco e modificatori restano validi anche quando il simbolo viene
    /// ricalcolato.
    pub fn unit_state(
        &self,
        doc_key: &str,
        unit_key: &str,
    ) -> DbResult<Option<(bool, bool, UnitModifiers)>> {
        let record = self
            .conn
            .query_row(
                "SELECT locked, hidden, modifiers FROM document_overrides
                 WHERE doc_key = ?1 AND unit_key = ?2",
                params![doc_key, unit_key],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)? != 0,
                        row.get::<_, i64>(1)? != 0,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;
        Ok(record.map(|(locked, hidden, modifiers)| {
            let parsed = serde_json::from_str::<UnitModifiers>(&modifiers).unwrap_or_default();
            (locked, hidden, parsed)
        }))
    }

    /// Aggiorna soltanto lo stato dell'unità (blocco, visibilità, modificatori).
    /// Il simbolo scelto non viene toccato: sbloccare un'unità la rende
    /// rivalutabile senza perdere il pittogramma finché non viene ricalcolato.
    pub fn set_unit_state(
        &self,
        doc_key: &str,
        unit_key: &str,
        locked: bool,
        hidden: bool,
        modifiers: &UnitModifiers,
    ) -> DbResult<()> {
        let modifiers = serde_json::to_string(modifiers).unwrap_or_else(|_| "{}".to_string());
        self.conn.execute(
            "INSERT INTO document_overrides(doc_key, unit_key, symbol_id, concept_id, locked, hidden, modifiers, updated_at)
             VALUES (?1, ?2, NULL, NULL, ?3, ?4, ?5, ?6)
             ON CONFLICT(doc_key, unit_key) DO UPDATE SET
                locked = excluded.locked,
                hidden = excluded.hidden,
                modifiers = excluded.modifiers,
                updated_at = excluded.updated_at",
            params![doc_key, unit_key, locked as i64, hidden as i64, modifiers, now_iso()],
        )?;
        Ok(())
    }

    pub fn clear_document_override(&self, doc_key: &str, unit_key: &str) -> DbResult<()> {
        self.conn.execute(
            "DELETE FROM document_overrides WHERE doc_key = ?1 AND unit_key = ?2",
            params![doc_key, unit_key],
        )?;
        Ok(())
    }

    pub fn record_search(&self, term: &str) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO search_statistics(term, hits, last_used) VALUES (?1, 1, ?2)
             ON CONFLICT(term) DO UPDATE SET hits = hits + 1, last_used = excluded.last_used",
            params![term.to_lowercase(), now_iso()],
        )?;
        Ok(())
    }

    pub fn frequency(&self, term: &str) -> i64 {
        self.conn
            .query_row(
                "SELECT hits FROM search_statistics WHERE term = ?1",
                params![term.to_lowercase()],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .ok()
            .flatten()
            .unwrap_or(0)
    }

    pub fn statistics(&self) -> DbResult<LibraryStats> {
        let count = |sql: &str| -> i64 {
            self.conn
                .query_row(sql, [], |row| row.get::<_, i64>(0))
                .unwrap_or(0)
        };
        Ok(LibraryStats {
            symbols: count("SELECT COUNT(*) FROM symbols WHERE hide = 0"),
            concepts: count("SELECT COUNT(*) FROM concepts"),
            lemmas: count("SELECT COUNT(*) FROM lemmas"),
            packs: count("SELECT COUNT(*) FROM symbol_packs"),
            expressions: count("SELECT COUNT(*) FROM expressions"),
            packs_detail: self.list_packs()?,
        })
    }

    pub fn list_packs(&self) -> DbResult<Vec<PackInfo>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.name, p.version, p.license, p.license_url, p.source_url, p.author,
                    p.commercial_ok, p.description,
                    (SELECT COUNT(*) FROM symbols s WHERE s.pack_id = p.id AND s.hide = 0)
             FROM symbol_packs p ORDER BY p.builtin DESC, p.name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(PackInfo {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                license: row.get(3)?,
                license_url: row.get(4)?,
                source_url: row.get(5)?,
                author: row.get(6)?,
                commercial_ok: row.get::<_, i64>(7)? != 0,
                description: row.get(8)?,
                symbol_count: row.get(9)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn attributions(&self) -> DbResult<Vec<AttributionEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.label, s.pack_id, p.name, s.author, s.rights_holder, s.license,
                    s.license_url, s.source_url, s.constraints, s.modifications
             FROM symbols s JOIN symbol_packs p ON p.id = s.pack_id
             ORDER BY p.name, s.label",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(AttributionEntry {
                symbol_id: row.get(0)?,
                label: row.get(1)?,
                pack_id: row.get(2)?,
                pack_name: row.get(3)?,
                author: row.get(4)?,
                rights_holder: row.get(5)?,
                license: row.get(6)?,
                license_url: row.get(7)?,
                source_url: row.get(8)?,
                constraints: row.get(9)?,
                modifications: row.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn setting(&self, key: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// Global Symbols è un repertorio esterno che può restituire materiale per
    /// adulti. Resta attivo solo quando l'utente ha scelto **sia** «contenuti
    /// espliciti» **sia** «Global Symbols» nelle preferenze (`ui.settings`):
    /// un valore assente, illeggibile o incoerente vale disattivato. Il
    /// controllo è nel motore, non solo nell'interfaccia, così anche la
    /// simbolizzazione automatica e le importazioni restano coerenti.
    pub fn global_symbols_enabled(&self) -> bool {
        let Some(raw) = self.setting("ui.settings") else {
            return false;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
            return false;
        };
        let flag = |name: &str| {
            value
                .get(name)
                .and_then(|item| item.as_bool())
                .unwrap_or(false)
        };
        flag("global_symbols") && flag("show_explicit_symbols")
    }

    /// Clausola SQL statica per escludere il repertorio Global Symbols quando
    /// è disattivato. Non contiene input dell'utente: il testo è scelto solo
    /// dal valore booleano, quindi non serve un parametro in più nelle query.
    fn global_symbols_clause(&self) -> &'static str {
        if self.global_symbols_enabled() {
            ""
        } else {
            " AND s.pack_id <> 'globalsymbols'"
        }
    }

    /// Rimuove cache e statistiche d'uso (privacy, §30).
    pub fn clear_history(&self) -> DbResult<()> {
        self.conn.execute("DELETE FROM search_statistics", [])?;
        Ok(())
    }

    pub fn hide_symbol(&self, symbol_id: &str, hide: bool) -> DbResult<()> {
        self.conn.execute(
            "UPDATE symbols SET hide = ?2 WHERE id = ?1",
            params![symbol_id, hide as i64],
        )?;
        Ok(())
    }

    pub fn insert_import_log(&self, pack_id: Option<&str>, action: &str, detail: &str, warnings: &str) {
        let _ = self.conn.execute(
            "INSERT INTO import_log(pack_id, action, detail, warnings, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![pack_id, action, detail, warnings, now_iso()],
        );
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }
}

/// Costruisce una query FTS5 tollerante: solo caratteri alfanumerici,
/// prefisso su ogni parola, AND tra le parole.
fn fts_query(query: &str) -> String {
    let words: Vec<String> = query
        .split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
        })
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return String::new();
    }
    words
        .iter()
        .map(|w| format!("\"{}\"*", w.to_lowercase()))
        .collect::<Vec<_>>()
        .join(" AND ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_asset_paths_handles_windows_and_macos_paths() {
        let root = tempfile::tempdir().unwrap();
        let resources = root.path().join("resources");
        let assets = root.path().join("assets");
        let core_svg = resources.join("symbol-packs").join("core").join("a.svg");
        let arasaac_png = assets.join("arasaac").join("picto_42.png");
        std::fs::create_dir_all(core_svg.parent().unwrap()).unwrap();
        std::fs::create_dir_all(arasaac_png.parent().unwrap()).unwrap();
        std::fs::write(&core_svg, "<svg/>").unwrap();
        std::fs::write(&arasaac_png, b"png").unwrap();
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        db.conn()
            .execute(
                "INSERT INTO symbol_packs(id, name, version, commercial_ok, license, installed_at) VALUES ('core', 'Core', '1', 1, 'CC BY-NC-SA 4.0', '2026-11-08')",
                [],
            )
            .unwrap();
        db.conn()
            .execute(
                "INSERT INTO symbols(id, pack_id, label, format, license, created_at) VALUES ('core.a', 'core', 'a', 'svg', 'CC BY-NC-SA 4.0', '2026-11-08')",
                [],
            )
            .unwrap();
        db.conn()
            .execute(
                "INSERT INTO symbols(id, pack_id, label, format, license, created_at) VALUES ('arasaac.picto.42', 'core', 'b', 'png', 'CC BY-NC-SA 4.0', '2026-11-08')",
                [],
            )
            .unwrap();
        // Percorsi di un altro sistema operativo: backslash Windows e
        // assoluto macOS che non esiste su questa macchina.
        db.conn()
            .execute(
                "INSERT INTO symbol_assets(symbol_id, storage, path) VALUES ('core.a', 'file', ?1)",
                ["C:\\app\\resources\\symbol-packs\\core\\a.svg"],
            )
            .unwrap();
        db.conn()
            .execute(
                "INSERT INTO symbol_assets(symbol_id, storage, path) VALUES ('arasaac.picto.42', 'file', ?1)",
                ["/Users/altra/Library/Application Support/assets/arasaac/picto_42.png"],
            )
            .unwrap();
        let repaired = db.repair_asset_paths(&resources, &assets).unwrap();
        assert_eq!(repaired, 2);
        let paths: Vec<String> = db
            .conn()
            .prepare("SELECT path FROM symbol_assets ORDER BY symbol_id")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert_eq!(paths[0], arasaac_png.to_string_lossy().to_string());
        assert_eq!(paths[1], core_svg.to_string_lossy().to_string());
    }

    #[test]
    fn fts_query_is_safe() {
        let q = fts_query("pesca \"frutto\" OR *");
        assert_eq!(q, "\"pesca\"* AND \"frutto\"* AND \"or\"*");
        assert!(!q.contains('('));
    }

    #[test]
    fn legacy_core_override_migrates_to_external_symbol_before_deletion() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        for (id, name) in [("core", "Core"), ("arasaac", "ARASAAC")] {
            db.conn()
                .execute(
                    "INSERT INTO symbol_packs
                     (id, name, version, commercial_ok, license, installed_at)
                     VALUES (?1, ?2, '1', 0, 'CC BY-NC-SA 4.0', '2026-11-26')",
                    params![id, name],
                )
                .unwrap();
        }
        db.conn()
            .execute(
                "INSERT INTO concepts(id, label, meaning, category) VALUES ('animal.dog', 'cane', 'animale domestico', 'animali')",
                [],
            )
            .unwrap();
        for (id, pack) in [("core.dog", "core"), ("arasaac.dog", "arasaac")] {
            db.conn()
                .execute(
                    "INSERT INTO symbols
                     (id, concept_id, pack_id, label, format, license, created_at)
                     VALUES (?1, 'animal.dog', ?2, 'cane', 'svg', 'CC BY-NC-SA 4.0', '2026-11-26')",
                    params![id, pack],
                )
                .unwrap();
        }
        db.set_document_override(
            "doc",
            "p1:0",
            Some("core.dog"),
            Some("animal.dog"),
            Some("cane"),
        )
        .unwrap();

        db.remove_legacy_core_symbols().unwrap();

        let override_record = db.document_override("doc", "p1:0").unwrap().unwrap();
        assert_eq!(override_record.symbol_id.as_deref(), Some("arasaac.dog"));
        assert_eq!(
            db.conn()
                .query_row(
                    "SELECT COUNT(*) FROM symbols WHERE pack_id = 'core'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            0
        );
    }

    #[test]
    fn unit_state_roundtrip_keeps_symbol_and_flags() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        db.set_document_override("doc.caadoc", "p1:2", Some("core.a"), Some("a"), Some("a"))
            .unwrap();
        let modifiers = UnitModifiers {
            plural: true,
            negation: false,
            past: false,
            future: false,
            manual: true,
        };
        db.set_unit_state("doc.caadoc", "p1:2", true, true, &modifiers)
            .unwrap();
        let (locked, hidden, stored) = db.unit_state("doc.caadoc", "p1:2").unwrap().unwrap();
        assert!(locked);
        assert!(hidden);
        assert!(stored.plural && stored.manual);
        // Il simbolo scelto resta: cambiare visibilità non annulla la scelta.
        let record = db.document_override("doc.caadoc", "p1:2").unwrap().unwrap();
        assert_eq!(record.symbol_id.as_deref(), Some("core.a"));
        assert_eq!(record.concept_id.as_deref(), Some("a"));
        assert_eq!(record.surface.as_deref(), Some("a"));
        // Sbloccare rende l'unità di nuovo automatica.
        db.set_unit_state("doc.caadoc", "p1:2", false, true, &modifiers)
            .unwrap();
        assert!(db.document_override("doc.caadoc", "p1:2").unwrap().is_none());
    }

    #[test]
    fn migrations_apply_and_are_idempotent() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        db.migrate().unwrap();
        // La versione attesa è l'ultima migrazione registrata.
        let latest = migrations::MIGRATIONS.last().map(|item| item.version).unwrap();
        assert_eq!(db.schema_version().unwrap(), latest);
    }

    #[test]
    fn cleanup_hides_online_imports_that_extend_the_label() {
        let db = Database::open_memory().unwrap();
        db.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at TEXT NOT NULL
                );",
            )
            .unwrap();
        for migration in migrations::MIGRATIONS.iter().filter(|item| item.version < 5) {
            db.conn.execute_batch(migration.sql).unwrap();
        }
        db.conn
            .execute(
                "INSERT INTO symbol_packs(id, name, version, license, installed_at)
                 VALUES ('personal', 'Personale', '1', 'CC BY-NC-SA 4.0', '2026-01-01')",
                [],
            )
            .unwrap();
        let insert = "INSERT INTO symbols(id, pack_id, label, original_name, category, license, created_at, hide)
                      VALUES (?1, 'personal', ?2, ?3, ?4, 'CC BY-NC-SA 4.0', '2026-01-01', 0)";
        for (id, label, original, category) in [
            ("bad.pap", "pap", "pap test", "online"),
            ("bad.casa", "casa", "casa-grotta", "online"),
            ("good.cane", "cane", "cane", "online"),
            ("good.article", "cane", "Il cane", "online"),
            ("good.manual", "pap", "pap test", "personalizzato"),
        ] {
            db.conn
                .execute(insert, rusqlite::params![id, label, original, category])
                .unwrap();
        }
        let cleanup = migrations::MIGRATIONS
            .iter()
            .find(|item| item.version == 5)
            .unwrap();
        db.conn.execute_batch(cleanup.sql).unwrap();
        let hidden = |id: &str| -> i64 {
            db.conn
                .query_row(
                    "SELECT hide FROM symbols WHERE id = ?1",
                    rusqlite::params![id],
                    |row| row.get(0),
                )
                .unwrap()
        };
        assert_eq!(hidden("bad.pap"), 1);
        assert_eq!(hidden("bad.casa"), 1);
        assert_eq!(hidden("good.cane"), 0);
        assert_eq!(hidden("good.article"), 0);
        // Un import manuale con la stessa estensione non viene toccato.
        assert_eq!(hidden("good.manual"), 0);
    }

    #[test]
    fn settings_roundtrip() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        db.set_setting("theme", "dark").unwrap();
        assert_eq!(db.setting("theme").as_deref(), Some("dark"));
    }

    #[test]
    fn global_symbols_needs_both_explicit_and_provider_choice() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        assert!(!db.global_symbols_enabled(), "senza preferenze è spento");
        db.set_setting("ui.settings", r#"{"global_symbols":true}"#)
            .unwrap();
        assert!(!db.global_symbols_enabled(), "serve anche l'opzione espliciti");
        db.set_setting("ui.settings", r#"{"show_explicit_symbols":true}"#)
            .unwrap();
        assert!(!db.global_symbols_enabled(), "i contenuti espliciti da soli non bastano");
        db.set_setting(
            "ui.settings",
            r#"{"show_explicit_symbols":true,"global_symbols":true}"#,
        )
        .unwrap();
        assert!(db.global_symbols_enabled());
    }

    #[test]
    fn search_hides_global_symbols_until_enabled() {
        let mut db = Database::open_memory().unwrap();
        db.migrate().unwrap();
        for (id, name) in [("core", "Core"), ("globalsymbols", "Global Symbols")] {
            db.conn()
                .execute(
                    "INSERT INTO symbol_packs(id, name, version, commercial_ok, license, installed_at)
                     VALUES (?1, ?2, '1', 1, 'CC BY-NC-SA 4.0', '2026-12-02')",
                    rusqlite::params![id, name],
                )
                .unwrap();
        }
        for (id, pack) in [("core.cane", "core"), ("gs.cane", "globalsymbols")] {
            db.conn()
                .execute(
                    "INSERT INTO symbols(id, pack_id, label, format, license, created_at)
                     VALUES (?1, ?2, 'cane', 'svg', 'CC BY-NC-SA 4.0', '2026-12-02')",
                    rusqlite::params![id, pack],
                )
                .unwrap();
        }
        let filters = SymbolFilters::default();
        let hidden = db.search_symbols("cane", 50, 0, &filters).unwrap();
        assert!(hidden.items.iter().all(|item| item.pack_id != "globalsymbols"));
        assert!(hidden.items.iter().any(|item| item.pack_id == "core"));

        db.set_setting(
            "ui.settings",
            r#"{"show_explicit_symbols":true,"global_symbols":true}"#,
        )
        .unwrap();
        let visible = db.search_symbols("cane", 50, 0, &filters).unwrap();
        assert!(visible.items.iter().any(|item| item.pack_id == "globalsymbols"));
    }
}
