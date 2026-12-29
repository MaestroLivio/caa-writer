//! Modalità sviluppatore per i pacchetti della libreria.
//!
//! Attiva solo nelle build di sviluppo (debug) e solo se il processo è stato
//! avviato con `CAA_WRITER_DEV_LIBRARY=1` oppure con l'argomento
//! `--dev-library`. Consente di elencare, aprire, anteprimare, salvare,
//! sostituire, aggiungere, ritirare e ripristinare documenti dentro `resources/library`.
//!
//! Le operazioni sono volutamente separate dal normale dispatch: in una build
//! di release `enabled()` restituisce sempre `false`, quindi nessun comando
//! può modificare la libreria installata.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::engine::Engine;
use crate::template_catalog;
use crate::universal::{LibraryEntry, LibraryManifest, UniversalDocument};
use crate::universal_build;

pub(crate) mod editor;
pub(crate) mod package;
pub(crate) mod generation;
mod extensions;

static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(value: bool) {
    ENABLED.store(value, Ordering::Relaxed);
}

/// Legge `CAA_WRITER_DEV_LIBRARY=1` o l'argomento `--dev-library`.
/// Nelle build di release non attiva nulla.
pub fn configure_from_process() {
    let requested = std::env::var("CAA_WRITER_DEV_LIBRARY")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
        || std::env::args().any(|argument| argument == "--dev-library");
    if requested && cfg!(debug_assertions) {
        set_enabled(true);
    }
}

/// La modalità sviluppatore è disponibile solo nelle build di debug.
pub fn enabled() -> bool {
    cfg!(debug_assertions) && ENABLED.load(Ordering::Relaxed)
}

fn ensure_enabled() -> Result<(), String> {
    if enabled() {
        Ok(())
    } else {
        Err(
            "Modalità sviluppatore non attiva. Avvia la versione dev con \
             `npm run dev:library` oppure con l'argomento `--dev-library`."
                .to_string(),
        )
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DevStatus {
    pub enabled: bool,
    pub transactional: bool,
    pub resources_dir: String,
    pub manifest_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DevDocument {
    pub id: String,
    pub title: String,
    pub path: String,
    pub source_type: String,
    pub kind: String,
    pub pages: usize,
    pub elements: usize,
    pub missing_symbols: usize,
    pub category_id: String,
    pub subcategory_id: String,
    pub subcategory: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DevPackage {
    pub id: String,
    pub name: String,
    pub description: String,
    pub count: usize,
    pub documents: Vec<DevDocument>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DevSaveResult {
    pub path: String,
    pub entry: LibraryEntry,
}

pub fn status(resources: &Path) -> DevStatus {
    DevStatus {
        enabled: enabled(),
        transactional: cfg!(any(target_os="linux", target_os="macos")),
        resources_dir: resources.to_string_lossy().to_string(),
        manifest_path: resources
            .join("library/manifest.json")
            .to_string_lossy()
            .to_string(),
    }
}

fn manifest_path(resources: &Path) -> PathBuf {
    resources.join("library/manifest.json")
}

fn library_root(resources: &Path) -> PathBuf {
    resources.join("library")
}

/// Risolve anche destinazioni ancora inesistenti. Non segue link spezzati.
fn resolved_destination(path: &Path) -> Result<PathBuf, String> {
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let mut existing = path.as_path();
    let mut suffix = Vec::new();
    loop {
        match existing.symlink_metadata() {
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                suffix.push(existing.file_name().ok_or("Percorso di scrittura ambiguo")?);
                existing = existing.parent().ok_or("Percorso senza cartella")?;
            }
            Err(e) => return Err(format!("Destinazione non verificabile: {e}")),
        }
    }
    let mut result = existing.canonicalize().map_err(|e| format!("Destinazione non verificabile: {e}"))?;
    result.extend(suffix.into_iter().rev());
    Ok(result)
}

/// Controlla tutta la catena prima di creare directory o file. La radice
/// (per esempio data_dir) può essere il percorso logico del volume utente.
pub(crate) fn check_descendant(root: &Path, path: &Path) -> Result<(), String> {
    let relative = path.strip_prefix(root).map_err(|_| "Percorso fuori dalla radice")?;
    let mut current = root.to_path_buf();
    for part in relative.components() {
        if !matches!(part, Component::Normal(_)) {
            return Err("Percorso di scrittura non valido".into());
        }
        current.push(part);
        if current.is_symlink() {
            return Err(format!("Collegamento non ammesso: {}", current.display()));
        }
    }
    if !resolved_destination(path)?.starts_with(resolved_destination(root)?) {
        return Err("Destinazione fuori dalla radice".into());
    }
    reject_shared_file(path)
}

fn reject_shared_file(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if path.metadata().is_ok_and(|m| m.is_file() && m.nlink() > 1) {
            return Err("File con più collegamenti. Scegli una nuova destinazione.".into());
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Salvataggio ed esportazione generici non sono operazioni di redazione.
pub fn check_output(resources: &Path, path: &Path) -> Result<(), String> {
    reject_shared_file(path)?;
    let target = resolved_destination(path)?;
    let root = resolved_destination(&library_root(resources))?;
    if target.starts_with(&root) || target.starts_with(resolved_destination(&resources.join(generation::HISTORY))?) {
        return Err("Libreria protetta. Scegli una copia personale o usa l’Editor universale in modalità sviluppatore.".into());
    }
    Ok(())
}

pub fn is_inside_library(resources: &Path, path: &Path) -> bool {
    match (resolved_destination(&library_root(resources)), resolved_destination(path)) {
        (Ok(root), Ok(target)) => target.starts_with(root),
        _ => false,
    }
}

fn check_editor_root(resources: &Path) -> Result<(), String> {
    ensure_enabled()?;
    let root = resolved_destination(&library_root(resources))?;
    if manifest_path(resources).is_symlink() || library_root(resources).is_symlink() {
        return Err("La redazione richiede un catalogo e una libreria locali".into());
    }
    if root.ancestors().any(|dir| dir.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("app"))) {
        return Err("Risorse dell’app installata protette. Usa una copia di sviluppo.".into());
    }
    Ok(())
}

fn read_manifest(resources: &Path) -> Result<LibraryManifest, String> {
    let path = manifest_path(resources);
    let raw = crate::text_io::read_lossy(&path)
        .map_err(|e| format!("lettura catalogo libreria {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("catalogo libreria non valido: {e}"))
}

fn write_manifest(resources: &Path, manifest: &LibraryManifest) -> Result<(), String> {
    let path = manifest_path(resources);
    let mut manifest = manifest.clone();
    for package in &mut manifest.packages {
        package.documents = manifest.entries.iter().filter(|e| e.category_id == package.id).count();
    }
    let source: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let known = serde_json::to_value(read_manifest(resources)?).map_err(|e|e.to_string())?;
    let mut next = serde_json::to_value(&manifest).map_err(|e|e.to_string())?;
    extensions::preserve(&source,&known,&mut next);
    // I materiali cambiano lista durante il ritiro e il ripristino.
    for (from,to) in [("entries","retired"),("retired","entries")] {
        if let Some(target)=next.get_mut(to) {
            extensions::preserve(&source[from],&known[from],target);
        }
    }
    let raw = serde_json::to_string_pretty(&next)
        .map_err(|e| format!("serializzazione catalogo libreria: {e}"))?;
    use std::io::Write;
    let tmp = path.with_extension("json.tmp");
    let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&tmp)
        .map_err(|e| format!("Preparazione catalogo: {e}"))?;
    let result = file.write_all(raw.as_bytes()).and_then(|_| file.sync_all());
    drop(file);
    result.and_then(|_| std::fs::rename(&tmp, &path)).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        format!("Scrittura catalogo: {e}")
    })
}

/// Converte un percorso in un percorso relativo a `resources`, con separatori
/// `/` come nel catalogo. Restituisce `None` se il file non è nella libreria.
fn relative_to_resources(resources: &Path, path: &Path) -> Option<String> {
    let root = library_root(resources);
    let canonical_root = root.canonicalize().ok()?;
    let canonical = path.canonicalize().ok()?;
    let relative = canonical.strip_prefix(&canonical_root).ok()?;
    let rel = Path::new("library").join(relative);
    Some(rel.to_string_lossy().replace('\\', "/"))
}

fn normalize_relative(relative: &str) -> Result<PathBuf, String> {
    let trimmed = relative.trim();
    if trimmed.is_empty() {
        return Err("Percorso vuoto".to_string());
    }
    let mut path = PathBuf::from(trimmed);
    if path.is_absolute() {
        return Err("Il percorso deve essere relativo alla cartella della libreria".to_string());
    }
    if path.starts_with("library") {
        path = path.strip_prefix("library").map_err(|_| "Percorso non valido".to_string())?.to_path_buf();
    }
    for component in path.components() {
        match component {
            Component::Normal(_) => {}
            _ => return Err("Il percorso contiene componenti non consentiti".to_string()),
        }
    }
    Ok(path)
}

/// Risolve un percorso esistente dentro `resources/library`.
pub fn resolve_existing(resources: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = normalize_relative(relative)?;
    let root = library_root(resources);
    let candidate = root.join(&rel);
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("cartella libreria non accessibile: {e}"))?;
    let canonical = candidate
        .canonicalize()
        .map_err(|e| format!("documento non trovato ({}): {e}", candidate.display()))?;
    if !canonical.starts_with(&canonical_root) {
        return Err("Il percorso esce dalla cartella della libreria".to_string());
    }
    if canonical.extension().and_then(|e| e.to_str()) != Some("caadoc") {
        return Err("Il documento deve avere estensione .caadoc".to_string());
    }
    Ok(canonical)
}

/// Risolve un percorso di destinazione, eventualmente non ancora esistente.
pub fn resolve_target(resources: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = normalize_relative(relative)?;
    let root = library_root(resources);
    if rel.components().next().is_none() {
        return Err("Percorso di destinazione vuoto".to_string());
    }
    let target = root.join(&rel);
    check_descendant(resources, &target)?;
    if target.extension().and_then(|e| e.to_str()) != Some("caadoc") {
        return Err("Il documento di destinazione deve avere estensione .caadoc".to_string());
    }
    let parent = target
        .parent()
        .ok_or_else(|| "Percorso di destinazione senza cartella".to_string())?;
    if !parent.exists() {
        return Err(format!("Cartella di destinazione inesistente: {}", parent.display()));
    }
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("cartella libreria non accessibile: {e}"))?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|e| format!("cartella di destinazione non accessibile: {e}"))?;
    if !canonical_parent.starts_with(&canonical_root) {
        return Err("La destinazione esce dalla cartella della libreria".to_string());
    }
    if target.exists() && !enabled() {
        return Err("La libreria è protetta: avvia la modalità sviluppatore per modificarla".to_string());
    }
    Ok(target)
}

/// Il ritocco grafico lascia invariati i metadati editoriali.
pub(crate) fn design_paths(resources: &Path, relative: &str) -> Result<(PathBuf, PathBuf), String> {
    check_editor_root(resources)?;
    let path = resolve_existing(resources, relative)?;
    check_descendant(resources, &library_root(resources).join(normalize_relative(relative)?))?;
    let rel = relative_to_resources(resources, &path).ok_or("Percorso non valido")?;
    let manifest = read_manifest(resources)?;
    let entry = manifest.entries.iter().find(|e| e.path == rel).ok_or("Materiale fuori catalogo")?;
    Ok((path, checked_preview(resources, entry)?))
}

fn checked_preview(resources: &Path, entry: &LibraryEntry) -> Result<PathBuf, String> {
    let relative = if entry.preview.is_empty() {
        format!("library/previews/{}.svg", entry.id)
    } else {
        entry.preview.clone()
    };
    let preview = resources.join(relative);
    check_descendant(resources, &preview)?;
    if preview.extension().and_then(|ext| ext.to_str()) != Some("svg")
        || preview.parent() != Some(resources.join("library/previews").as_path())
        || !is_inside_library(resources, &preview)
        || preview.is_symlink()
    {
        return Err("Percorso anteprima non valido".into());
    }
    Ok(preview)
}

pub fn packages(engine: &Engine) -> Result<Vec<DevPackage>, String> {
    ensure_enabled()?;
    let resources = &engine.paths.resources_dir;
    let manifest = read_manifest(resources)?;
    let mut map: std::collections::BTreeMap<String, DevPackage> = std::collections::BTreeMap::new();
    for entry in &manifest.entries {
        let class = template_catalog::classify(entry);
        let category_id = if entry.category_id.is_empty() {
            class.category_id
        } else {
            entry.category_id.clone()
        };
        let category_name = if entry.category.is_empty() {
            class.category
        } else {
            entry.category.clone()
        };
        let package = map.entry(category_id.clone()).or_insert_with(|| DevPackage {
            id: category_id.clone(),
            name: category_name,
            description: String::new(),
            count: 0,
            documents: Vec::new(),
        });
        package.count += 1;
        package.documents.push(DevDocument {
            id: entry.id.clone(),
            title: entry.title.clone(),
            path: entry.path.clone(),
            source_type: entry.source_type.clone(),
            kind: entry.kind.clone(),
            pages: entry.pages,
            elements: entry.elements,
            missing_symbols: entry.missing_symbols,
            category_id: category_id.clone(),
            subcategory_id: if entry.subcategory_id.is_empty() {
                class.subcategory_id
            } else {
                entry.subcategory_id.clone()
            },
            subcategory: if entry.subcategory.is_empty() {
                class.subcategory
            } else {
                entry.subcategory.clone()
            },
        });
    }
    let mut packages: Vec<DevPackage> = map.into_values().collect();
    for package in &mut packages {
        if package.description.is_empty() {
            package.description = format!(
                "Pacchetto «{}» con {} documenti.",
                package.name, package.count
            );
        }
        package.documents.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    }
    packages.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    package::project(resources, &manifest, &mut packages)?;
    Ok(packages)
}

/// Importazione personale: conserva anche le voci ZIP che il modello non
/// conosce. create_new impedisce la sostituzione di un omonimo tra due import.
pub(crate) fn private_copy(engine: &Engine, source: &Path, title: &str) -> Result<PathBuf, String> {
    let folder = engine.paths.data_dir.join("library/imported");
    check_output(&engine.paths.resources_dir, &folder)?;
    check_descendant(&engine.paths.data_dir, &folder)?;
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let mut input = std::fs::File::open(source).map_err(|e| e.to_string())?;
    let slug = crate::pictogram_import::slugify(title);
    let stem = if slug.is_empty() { "materiale" } else { &slug };
    for n in 1..=10000 {
        let name = if n == 1 { stem.to_owned() } else { format!("{stem}-{n}") };
        let target = folder.join(format!("{name}.caadoc"));
        let mut output = match std::fs::File::create_new(&target) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        };
        let saved = std::io::copy(&mut input, &mut output).and_then(|_| output.sync_all());
        drop(output);
        if let Err(e) = saved {
            let _ = std::fs::remove_file(&target);
            return Err(format!("Importazione interrotta: {e}"));
        }
        return Ok(target);
    }
    Err("Troppe copie omonime".into())
}

pub fn open_document(engine: &Engine, relative: &str) -> Result<crate::commands::OpenedUniversalDocument, String> {
    ensure_enabled()?;
    let path = resolve_existing(&engine.paths.resources_dir, relative)?;
    let document = crate::universal::load_from_caadoc(&path)?;
    Ok(crate::commands::OpenedUniversalDocument {
        document,
        path: path.to_string_lossy().to_string(),
    })
}

pub fn preview(engine: &Engine, relative: &str) -> Result<String, String> {
    ensure_enabled()?;
    let path = resolve_existing(&engine.paths.resources_dir, relative)?;
    let document = crate::universal::load_from_caadoc(&path)?;
    let rendered = document.render()?;
    rendered
        .pages
        .first()
        .map(crate::universal::render_page_svg)
        .ok_or_else(|| "documento senza pagine".to_string())
}

pub(crate) fn document_revision(resources:&Path,relative:&str) -> Result<String,String> {
    use sha2::{Digest,Sha256};
    let (path,_) = design_paths(resources,relative)?;
    let mut hash=Sha256::new();
    hash.update(generation::current(resources)?);
    hash.update(std::fs::read(path).map_err(|e|e.to_string())?);
    Ok(format!("{:x}",hash.finalize()))
}

pub(crate) fn save_reviewed(engine:&Engine, document:&UniversalDocument, relative:&str, revision:&str) -> Result<serde_json::Value,String> {
    let resources=&engine.paths.resources_dir;
    let (generation_id, (saved, bytes))=generation::publish(resources,"save",vec![relative.into()],None, |stage| {
        if document_revision(stage,relative)? != revision {
            return Err(crate::dev_design::STALE.into());
        }
        let saved=save_document(stage, document, relative)?;
        let bytes=std::fs::read(&saved.path).map_err(|e|e.to_string())?;
        Ok((saved,bytes))
    })?;
    let path=resources.join(&saved.entry.path);
    use sha2::{Digest,Sha256};
    let mut hash=Sha256::new();
    hash.update(generation_id);
    hash.update(bytes);
    Ok(serde_json::json!({"entry":saved.entry,"path":path,"revision":format!("{:x}",hash.finalize())}))
}

fn check_locked(original: &UniversalDocument, document: &UniversalDocument) -> Result<(), String> {
    if original.id != document.id {
        return Err("Identificativo del documento cambiato. Riapri il materiale.".into());
    }
    for page in &original.pages {
        for locked in page.elements.iter().filter(|e| e.locked) {
            let current = document.page(&page.id)
                .and_then(|p| p.elements.iter().find(|e| e.id == locked.id));
            if serde_json::to_value(current).map_err(|e| e.to_string())?
                != serde_json::to_value(locked).map_err(|e| e.to_string())?
            {
                return Err(format!("Elemento bloccato: {}", locked.id));
            }
        }
    }
    Ok(())
}

fn save_document(
    resources: &Path,
    document: &UniversalDocument,
    relative: &str,
) -> Result<DevSaveResult, String> {
    let (path, _) = design_paths(resources, relative)?;
    crate::universal::validate(document)?;
    let mut loaded = crate::export::caadoc::load(&path)?;
    if !loaded.warnings.is_empty() {
        return Err(loaded.warnings.join(", "));
    }
    let raw = loaded.universal.take().ok_or("Usa una copia per migrare il documento precedente")?;
    let original: UniversalDocument = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    check_locked(&original, document)?;
    loaded.title = document.title.clone();
    let text = universal_build::plain_text(document);
    if text != universal_build::plain_text(&original) {
        loaded.plain_text = text;
    }
    let before = serde_json::to_value(&original).map_err(|e| e.to_string())?;
    let after = serde_json::to_value(document).map_err(|e| e.to_string())?;
    let value = extensions::delta(&raw, &before, &after);
    let previous = universal_build::assets_from_document(&original);
    let additions = universal_build::assets_from_document(document).into_iter()
        .filter(|asset| !previous.iter().any(|old| old.symbol_id == asset.symbol_id
            && old.svg == asset.svg && old.png_base64 == asset.png_base64))
        .collect();
    crate::export::caadoc::save_editor(&path, &path, loaded, value, additions)?;
    // Lo stile e le altre modifiche senza effetto sul catalogo mantengono
    // il manifest originale, comprese le estensioni editoriali.
    let entry = read_manifest(resources)?.entries.into_iter()
        .find(|e| e.path == relative).ok_or("Materiale fuori catalogo")?;
    let fields = |doc: &UniversalDocument| {
        let derived = entry_from_document(doc, &entry.id, &entry.source_type,
            &entry.category_id, &entry.subcategory_id, &entry.category, &entry.subcategory, relative);
        serde_json::to_value(derived).map_err(|e| e.to_string())
    };
    if fields(&original)? == fields(document)? {
        write_preview(resources, &entry, document)?;
        return Ok(DevSaveResult { path: path.to_string_lossy().to_string(), entry });
    }
    refresh_entry_for_path(resources, &path)
}

fn replace_document(
    resources: &Path,
    relative: &str,
    source: &Path,
) -> Result<DevSaveResult, String> {
    check_editor_root(resources)?;
    if source.extension().and_then(|e| e.to_str()) != Some("caadoc") {
        return Err("Il file scelto deve essere un documento .caadoc".to_string());
    }
    let source_document = crate::universal::load_from_caadoc(source)?;
    let (target, _) = design_paths(resources, relative)?;
    let mut source_document = source_document;
    source_document.id = crate::universal::load_from_caadoc(&target)?.id;
    import_copy(source, &target, &source_document)?;
    let result = refresh_entry_for_path_preserving(resources, &target)?;
    Ok(result)
}

fn import_copy(source: &Path, target: &Path, document: &UniversalDocument) -> Result<(), String> {
    let loaded = crate::export::caadoc::load(source)?;
    let mut value = serde_json::to_value(document).map_err(|e| e.to_string())?;
    if let Some(raw) = &loaded.universal {
        let base: UniversalDocument = serde_json::from_value(raw.clone()).map_err(|e|e.to_string())?;
        let known=serde_json::to_value(base).map_err(|e|e.to_string())?;
        extensions::preserve(raw,&known,&mut value);
    }
    crate::export::caadoc::save_editor(source, target, loaded, value, Vec::new())
}

fn new_target(resources: &Path, manifest: &LibraryManifest, folder: &str, document: &UniversalDocument) -> Result<(String,String), String> {
    let base_id = if document.id.trim().is_empty() {
        crate::pictogram_import::slugify(&document.title)
    } else {
        crate::pictogram_import::slugify(&document.id)
    };
    let base_id = if base_id.is_empty() { "documento".to_string() } else { base_id };
    let id = unique_id(manifest, resources, folder, &base_id);
    let relative = format!("library/{folder}/{id}.caadoc");
    for name in [&relative, &format!("library/previews/{id}.svg")] {
        let path = resources.join(name);
        check_descendant(resources, &path)?;
        if path.exists() { return Err(format!("Destinazione già occupata: {name}")); }
    }
    Ok((id,relative))
}

fn add_document(
    resources: &Path,
    source: &Path,
    folder: &str,
    category_id: &str,
    subcategory_id: &str,
    category_name: &str,
    subcategory_name: &str,
) -> Result<DevSaveResult, String> {
    check_editor_root(resources)?;
    if folder != "boards" && folder != "templates" {
        return Err("Cartella di destinazione non valida: usa «boards» o «templates»".to_string());
    }
    if source.extension().and_then(|e| e.to_str()) != Some("caadoc") {
        return Err("Il file scelto deve essere un documento .caadoc".to_string());
    }
    let mut document = crate::universal::load_from_caadoc(source)?;
    let manifest = read_manifest(resources)?;
    let (id, relative) = new_target(resources, &manifest, folder, &document)?;
    document.id = id.clone();
    let target = resolve_target(resources, &relative)?;
    import_copy(source, &target, &document)?;
    let mut entry = entry_from_document(
        &document,
        &id,
        if folder == "boards" { "board" } else { "template" },
        category_id,
        subcategory_id,
        category_name,
        subcategory_name,
        &format!("library/{folder}/{id}.caadoc"),
    );
    let class = template_catalog::classify(&entry);
    if entry.category_id.is_empty() {
        entry.category_id = class.category_id;
    }
    if entry.subcategory_id.is_empty() {
        entry.subcategory_id = class.subcategory_id;
    }
    if entry.subcategory.is_empty() {
        entry.subcategory = class.subcategory;
    }
    if entry.category.is_empty() {
        entry.category = class.category;
    }
    if entry.audience.is_empty() {
        entry.audience = class.audience;
    }
    if entry.objective.is_empty() {
        entry.objective = class.objective;
    }
    if entry.tags.is_empty() {
        entry.tags = class.tags;
    }
    if entry.complexity.is_empty() {
        entry.complexity = class.complexity;
    }
    entry.preview = format!("library/previews/{id}.svg");
    let mut manifest = manifest;
    manifest.entries.push(entry.clone());
    manifest.generated_at = crate::util::now_iso();
    write_manifest(resources, &manifest)?;
    write_preview(resources, &entry, &document)?;
    Ok(DevSaveResult {
        path: target.to_string_lossy().to_string(),
        entry,
    })
}

/// Aggiorna la voce di catalogo dopo un salvataggio normale dell'editor.
fn refresh_entry_for_path(resources: &Path, path: &Path) -> Result<DevSaveResult, String> {
    check_editor_root(resources)?;
    refresh_entry_for_path_preserving(resources, path)
}

fn refresh_entry_for_path_preserving(resources: &Path, path: &Path) -> Result<DevSaveResult, String> {
    let rel = relative_to_resources(resources, path)
        .ok_or_else(|| "Il documento non è dentro la libreria".to_string())?;
    let document = crate::universal::load_from_caadoc(path)?;
    let mut manifest = read_manifest(resources)?;
    let index = manifest
        .entries
        .iter()
        .position(|entry| entry.path == rel);
    let new_entry = match index {
        Some(index) => {
            let existing = manifest.entries[index].clone();
            let mut entry = entry_from_document(
                &document,
                &existing.id,
                &existing.source_type,
                &existing.category_id,
                &existing.subcategory_id,
                &existing.category,
                &existing.subcategory,
                &rel,
            );
            // Conserva la tassonomia e le scelte editoriali esistenti.
            entry.category_id = existing.category_id;
            entry.subcategory_id = existing.subcategory_id;
            entry.category = existing.category;
            entry.subcategory = existing.subcategory;
            entry.audience = existing.audience;
            entry.objective = existing.objective;
            entry.tags = existing.tags;
            entry.complexity = existing.complexity;
            entry.printable = existing.printable;
            entry.customizable = existing.customizable;
            entry.featured = existing.featured;
            entry.id = existing.id.clone();
            entry.preview = if existing.preview.is_empty() {
                format!("library/previews/{}.svg", existing.id)
            } else {
                existing.preview
            };
            manifest.entries[index] = entry.clone();
            entry
        }
        None => return Err("Documento non attivo nel catalogo".into()),
    };
    manifest.generated_at = crate::util::now_iso();
    write_manifest(resources, &manifest)?;
    write_preview(resources, &new_entry, &document)?;
    Ok(DevSaveResult {
        path: path.to_string_lossy().to_string(),
        entry: new_entry,
    })
}

fn write_preview(resources: &Path, entry: &LibraryEntry, document: &UniversalDocument) -> Result<(), String> {
    let path = checked_preview(resources, entry)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cartella anteprima: {e}"))?;
    }
    let svg = universal_build::preview_svg(document)?;
    std::fs::write(&path, svg).map_err(|e| format!("scrittura anteprima: {e}"))
}

fn entry_from_document(
    document: &UniversalDocument,
    id: &str,
    source_type: &str,
    category_id: &str,
    subcategory_id: &str,
    category_name: &str,
    subcategory_name: &str,
    relative: &str,
) -> LibraryEntry {
    let pages = document.pages.len();
    let elements = document.pages.iter().map(|page| page.elements.len()).sum();
    let missing_symbols = count_missing_symbols(document);
    let interactive = document.pages.iter().flat_map(|page| page.elements.iter()).any(|element| {
        element
            .action
            .as_ref()
            .map(|action| action.action_type != "speak" && action.action_type != "none")
            .unwrap_or(false)
    });
    let needs_symbols = document.pages.iter().flat_map(|page| page.elements.iter()).any(|element| {
        element.symbol_id.is_some()
            || element.svg.is_some()
            || element
                .grid
                .as_ref()
                .map(|grid| grid.cells.iter().any(|cell| cell.symbol_id.is_some() || cell.svg.is_some()))
                .unwrap_or(false)
    });
    LibraryEntry {
        id: id.to_string(),
        title: document.title.clone(),
        category: category_name.to_string(),
        description: document.description.clone(),
        source_type: source_type.to_string(),
        kind: document.kind.clone(),
        pages,
        elements,
        interactive,
        missing_symbols,
        path: relative.to_string(),
        preview: format!("library/previews/{id}.svg"),
        category_id: category_id.to_string(),
        subcategory_id: subcategory_id.to_string(),
        subcategory: subcategory_name.to_string(),
        audience: document
            .metadata
            .get("audience")
            .and_then(|value| value.as_str())
            .unwrap_or("primaria")
            .to_string(),
        objective: document.description.clone(),
        tags: Vec::new(),
        complexity: if elements > 24 {
            "articolato".to_string()
        } else if elements > 8 {
            "intermedio".to_string()
        } else {
            "base".to_string()
        },
        needs_symbols,
        printable: true,
        customizable: true,
        featured: false,
    }
}

fn count_missing_symbols(document: &UniversalDocument) -> usize {
    let mut missing = 0usize;
    for page in &document.pages {
        for element in &page.elements {
            if element
                .metadata
                .get("missing_symbol")
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
            {
                missing += 1;
            }
            if element
                .grid
                .as_ref()
                .map(|grid| grid.cells.iter().filter(|cell| cell.missing_symbol).count())
                .unwrap_or(0)
                > 0
            {
                missing += element
                    .grid
                    .as_ref()
                    .map(|grid| grid.cells.iter().filter(|cell| cell.missing_symbol).count())
                    .unwrap_or(0);
            }
        }
    }
    missing
}

fn unique_id(
    manifest: &LibraryManifest,
    resources: &Path,
    folder: &str,
    base: &str,
) -> String {
    let mut candidate = base.to_string();
    let mut counter = 2usize;
    loop {
        let exists_in_manifest = manifest.entries.iter().chain(&manifest.retired).any(|entry| entry.id == candidate);
        let exists_on_disk = resources
            .join("library")
            .join(folder)
            .join(format!("{candidate}.caadoc"))
            .exists();
        if !exists_in_manifest && !exists_on_disk {
            return candidate;
        }
        candidate = format!("{base}_{counter}");
        counter += 1;
    }
}

#[cfg(test)]
mod parity;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppPaths;
    use crate::universal::{add_grid_page, build_document, UniversalDocument};
    use std::sync::Mutex;

    pub(super) static TEST_LOCK: Mutex<()> = Mutex::new(());

    pub(super) fn copy_dir(source: &Path, target: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(target)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            let path = entry.path();
            let destination = target.join(entry.file_name());
            if path.is_dir() {
                copy_dir(&path, &destination)?;
            } else {
                std::fs::copy(&path, &destination)?;
            }
        }
        Ok(())
    }

    fn sample_document(title: &str) -> UniversalDocument {
        let mut document = build_document("dev-sample", title, "mixed", "A4", "portrait");
        add_grid_page(&mut document, "home", "Home", 2, 2).unwrap();
        document
    }

    fn write_sample(path: &Path, title: &str) {
        let document = sample_document(title);
        let assets = universal_build::assets_from_document(&document);
        universal_build::save_universal(path, &document, &assets).unwrap();
    }

    #[test]
    fn developer_library_add_replace_save_retire_restore_roundtrip() {
        let _guard = TEST_LOCK.lock().unwrap();
        set_enabled(true);
        let temp = tempfile::tempdir().unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("resources");
        let resources = temp.path().join("resources");
        std::fs::create_dir_all(&resources).unwrap();
        copy_dir(&repo.join("dictionaries"), &resources.join("dictionaries")).unwrap();
        copy_dir(&repo.join("symbol-packs/core"), &resources.join("symbol-packs/core")).unwrap();
        std::fs::create_dir_all(resources.join("library/boards")).unwrap();
        std::fs::create_dir_all(resources.join("library/templates")).unwrap();
        std::fs::create_dir_all(resources.join("library/previews")).unwrap();
        std::fs::write(
            resources.join("library/manifest.json"),
            serde_json::to_string_pretty(&LibraryManifest::default()).unwrap(),
        )
        .unwrap();
        let engine = Engine::new(AppPaths::new(temp.path().join("data"), resources.clone())).unwrap();

        let source = temp.path().join("source.caadoc");
        write_sample(&source, "Documento di prova");
        let first = private_copy(&engine, &source, "Scuola").unwrap();
        let second = private_copy(&engine, &source, "Scuola").unwrap();
        assert_ne!(first, second);
        for copy in [first, second] {
            assert_eq!(std::fs::read(copy).unwrap(), std::fs::read(&source).unwrap());
        }
        let added = add_document(
            &resources,
            &source,
            "templates",
            "aac",
            "tabelle",
            "Comunicazione aumentativa e alternativa",
            "Tabelle di comunicazione",
        )
        .unwrap();
        assert!(Path::new(&added.path).exists());
        assert_eq!(added.entry.title, "Documento di prova");

        let packages = packages(&engine).unwrap();
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].documents.len(), 1);
        assert_eq!(packages[0].documents[0].title, "Documento di prova");

        let opened = open_document(&engine, &added.entry.path).unwrap();
        assert_eq!(opened.document.title, "Documento di prova");
        assert!(!preview(&engine, &added.entry.path).unwrap().is_empty());

        let mut renamed = opened.document;
        let mut locked = crate::universal::new_element("protected", "button", "Scelta manuale");
        locked.locked = true;
        renamed.page_mut("home").unwrap().elements.push(locked);
        renamed.title = "Documento rinominato".to_string();
        let saved = save_document(&resources, &renamed, &added.entry.path).unwrap();
        #[cfg(any(target_os="linux", target_os="macos"))]
        {
            let token=document_revision(&resources,&added.entry.path).unwrap();
            let response=save_reviewed(&engine,&renamed,&added.entry.path,&token).unwrap();
            assert_eq!(response["revision"],document_revision(&resources,&added.entry.path).unwrap());
            assert!(save_reviewed(&engine,&renamed,&added.entry.path,&token).is_err());
        }
        assert_eq!(saved.entry.title, "Documento rinominato");

        let proposal = serde_json::json!({
            "path": added.entry.path, "page": "home", "ids": ["protected"],
            "style": {"background": "#ffeeaa"}
        });
        let error = crate::dev_design::run(&engine, &proposal, false).unwrap_err();
        assert!(error.contains("bloccato"), "{error}");
        let mut modified = renamed.clone();
        modified.page_mut("home").unwrap().elements.clear();
        assert!(save_document(&resources, &modified, &added.entry.path).is_err());
        assert_eq!(open_document(&engine, &added.entry.path).unwrap().document.page("home").unwrap().elements.len(), 1);

        let replacement = temp.path().join("replacement.caadoc");
        write_sample(&replacement, "Sostituto");
        let replaced = replace_document(&resources, &added.entry.path, &replacement).unwrap();
        assert_eq!(replaced.entry.title, "Sostituto");
        assert_eq!(replaced.entry.id, added.entry.id);

        #[cfg(any(target_os="linux", target_os="macos"))]
        for op in ["retire", "restore"] {
            let mut request = serde_json::json!({"change":{"op":op,"path":added.entry.path}});
            let preview = editor::run(&engine, &request, false).unwrap();
            request["revision"] = preview["revision"].clone();
            assert!(editor::run(&engine, &request, true).is_err());
            request["confirm"] = true.into();
            editor::run(&engine, &request, true).unwrap();
            assert!(editor::run(&engine, &request, true).is_err());
            assert!(Path::new(&added.path).exists());
            let manifest = read_manifest(&resources).unwrap();
            assert_eq!(manifest.entries.is_empty(), op == "retire");
            assert_eq!(manifest.retired.is_empty(), op == "restore");
        }
        set_enabled(false);
    }

    #[test]
    fn developer_library_refuses_paths_outside_library() {
        let _guard = TEST_LOCK.lock().unwrap();
        set_enabled(true);
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        std::fs::create_dir_all(resources.join("library/templates")).unwrap();
        std::fs::create_dir_all(resources.join("library/previews")).unwrap();
        std::fs::write(
            resources.join("library/manifest.json"),
            serde_json::to_string_pretty(&LibraryManifest::default()).unwrap(),
        )
        .unwrap();
        assert!(resolve_existing(&resources, "../evil.caadoc").is_err());
        assert!(resolve_target(&resources, "library/templates/../evil.caadoc").is_err());
        assert!(resolve_target(&resources, "library/templates/ok.caadoc").is_ok());
        let target = resources.join("library/templates/nuova/scheda.caadoc");
        assert!(check_output(&resources, &target).is_err());
        assert!(!target.parent().unwrap().exists());
        assert!(check_output(&resources, &temp.path().join("projects/copia.caadoc")).is_ok());
        assert!(check_editor_root(&temp.path().join("Writer.app/Contents/Resources")).is_err());
        #[cfg(unix)]
        {
            let link = temp.path().join("alias");
            std::os::unix::fs::symlink(resources.join("library"), &link).unwrap();
            assert!(check_output(&resources, &link.join("nuova/altro.pdf")).is_err());
        }
        set_enabled(false);
    }
}
