//! Contenitore nativo `.caadoc`.
//!
//! È uno ZIP con:
//! - `manifest.json`: formato, versione, data, applicazione;
//! - `document.json`: contenuto strutturato (testo + modelli dell'editor);
//! - `preferences.json`: scelte manuali legate al documento;
//! - `licenses.json`: attribuzioni dei simboli usati;
//! - `assets/symbols/<id>.svg`: pittogrammi vettoriali incorporati.
//!
//! Regola: il documento non dipende da URL esterni. Il salvataggio è atomico
//! (file temporaneo + rename) per non corrompere il documento in caso di
//! chiusura imprevista.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::model::{
    AttributionEntry, DocumentAsset, DocumentPayload, DocumentPreference, ExportResult,
    LoadedDocument,
};
use crate::util::now_iso;

pub const FORMAT_NAME: &str = "caadoc";
/// v3: aggiunge il documento universale accanto al testo e al layout legacy.
/// I documenti v1/v2 continuano a caricarsi e vengono migrati all'apertura.
pub const FORMAT_VERSION: u32 = 3;

pub fn save(
    path: &Path,
    payload: &DocumentPayload,
    attributions: &[AttributionEntry],
) -> Result<ExportResult, String> {
    save_checked(path, payload, attributions, |_| Ok(()))
}

fn save_checked(
    path: &Path,
    payload: &DocumentPayload,
    attributions: &(impl serde::Serialize + ?Sized),
    before_write: impl FnMut(&str) -> Result<(), String>,
) -> Result<ExportResult, String> {
    save_extended(path,payload,attributions,before_write,None)
}

fn save_extended(
    path: &Path,
    payload: &DocumentPayload,
    attributions: &(impl serde::Serialize + ?Sized),
    mut before_write: impl FnMut(&str) -> Result<(), String>,
    originals: Option<(&serde_json::Value,&serde_json::Value)>,
) -> Result<ExportResult, String> {
    // Il temporaneo esclusivo impedisce a due processi di scrivere insieme.
    // Dopo un arresto anomalo conserviamo l'eventuale copia da recuperare.
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let tmp = Path::new(&name);
    let file = File::options().write(true).create_new(true).open(tmp).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!("Salvataggio in corso o interrotto ({}). Attendi o usa Salva con nome.", tmp.display())
        } else {
            format!("impossibile creare il documento: {e}")
        }
    })?;

    let result = (|| -> Result<(), String> {
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut entry = |name: &str, content: &str| {
            before_write(name)?;
            write_entry(&mut zip, name, content, options)
        };

        let mut manifest = json!({
            "format": FORMAT_NAME,
            "version": FORMAT_VERSION,
            "created_at": now_iso(),
            "app": { "name": "CAA Writer", "version": env!("CARGO_PKG_VERSION") },
            "title": payload.title,
            "plain_text_chars": payload.plain_text.chars().count(),
            "assets": payload.assets.len(),
            "preferences": payload.preferences.len(),
            "license": "CC BY-NC-SA 4.0 (contenuti originali) — i pittogrammi di terzi conservano la licenza d'origine",
        });
        if let Some(fields)=originals.and_then(|pair|pair.0.as_object()) {
            for (k,v) in fields {
                if k == "created_at" || manifest.get(k).is_none() {
                    manifest[k] = v.clone();
                }
            }
        }
        entry("manifest.json", &manifest.to_string())?;

        let mut document = json!({
            "title": payload.title,
            "content": payload.content,
            "plain_text": payload.plain_text,
            "settings": payload.settings,
            "layout": payload.layout,
            "universal": payload.universal,
            "saved_at": now_iso(),
        });
        if let Some(fields)=originals.and_then(|pair|pair.1.as_object()) {
            for (k,v) in fields {
                if document.get(k).is_none() {
                    document[k] = v.clone();
                }
            }
        }
        entry("document.json", &document.to_string())?;
        entry(
            "preferences.json",
            &serde_json::to_string(&payload.preferences).map_err(|e| e.to_string())?,
        )?;
        entry(
            "licenses.json",
            &serde_json::to_string(attributions).map_err(|e| e.to_string())?,
        )?;
        // Testo semplice: garantisce il recupero del contenuto anche senza
        // l'applicazione (requisito: nessuna perdita di informazione).
        entry("plain.txt", &payload.plain_text)?;

        for asset in &payload.assets {
            match &asset.svg {
                Some(svg) => {
                    let name = format!("assets/symbols/{}.svg", sanitize_id(&asset.symbol_id));
                    entry(&name, svg)?;
                }
                None => {
                    if let Some(png) = &asset.png_base64 {
                        let name = format!("assets/symbols/{}.png.b64", sanitize_id(&asset.symbol_id));
                        entry(&name, png)?;
                    } else {
                        return Err(format!(
                            "simbolo {} senza dati incorporati",
                            asset.symbol_id
                        ));
                    }
                }
            }
        }

        before_write("finish")?;
        zip.finish().map_err(|e| format!("chiusura archivio: {e}"))?
            .sync_all().map_err(|e| format!("sincronizzazione archivio: {e}"))?;
        std::fs::rename(tmp, path).map_err(|e| format!("impossibile completare il salvataggio: {e}"))
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_file(tmp);
        return Err(error);
    }

    Ok(ExportResult {
        path: path.to_string_lossy().to_string(),
        warnings: Vec::new(),
    })
}

/// Legge una voce di testo dall'archivio senza dipendere dalla codifica: i
/// documenti creati da altre versioni o da strumenti esterni possono non essere
/// UTF-8 e non devono impedire l'apertura.
fn entry_text(archive: &mut ZipArchive<File>, name: &str) -> Result<String, String> {
    let mut entry = archive.by_name(name).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok(crate::text_io::decode_lossy(&bytes))
}

pub fn load(path: &Path) -> Result<LoadedDocument, String> {
    let file = File::open(path).map_err(|e| format!("documento non leggibile: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("archivio non valido: {e}"))?;
    let mut warnings: Vec<String> = Vec::new();

    let manifest_raw = entry_text(&mut archive, "manifest.json")
        .map_err(|_| "manca manifest.json: non è un documento CAA Writer".to_string())?;
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest_raw).map_err(|e| format!("manifest non valido: {e}"))?;

    if manifest.get("format").and_then(|v| v.as_str()) != Some(FORMAT_NAME) {
        return Err("il file non è un documento CAA Writer".to_string());
    }
    let version = manifest
        .get("version")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    if version > FORMAT_VERSION {
        warnings.push(format!(
            "documento creato con una versione più recente ({version}): alcune funzioni potrebbero non essere supportate"
        ));
    }

    let document_raw = entry_text(&mut archive, "document.json")
        .map_err(|_| "manca document.json".to_string())?;
    let document: serde_json::Value =
        serde_json::from_str(&document_raw).map_err(|e| format!("documento non valido: {e}"))?;

    let title = document
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Documento senza titolo")
        .to_string();
    let content = document
        .get("content")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let plain_text = document
        .get("plain_text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let settings = document
        .get("settings")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    let layout = document.get("layout").cloned().filter(|v| !v.is_null());
    let universal = document.get("universal").cloned().filter(|v| !v.is_null());

    let preferences: Vec<DocumentPreference> = read_json_entry(&mut archive, "preferences.json")
        .unwrap_or_else(|| {
            warnings.push("preferenze del documento assenti: uso le preferenze globali".to_string());
            Vec::new()
        });

    // Asset incorporati.
    let mut assets: Vec<DocumentAsset> = Vec::new();
    let names: Vec<String> = (0..archive.len())
        .filter_map(|i| archive.by_index(i).ok().map(|f| f.name().to_string()))
        .collect();
    for name in names {
        if let Some(rest) = name.strip_prefix("assets/symbols/") {
            if let Some(symbol_id) = rest.strip_suffix(".svg") {
                let mut bytes = Vec::new();
                if let Ok(mut entry) = archive.by_name(&name) {
                    if entry.read_to_end(&mut bytes).is_ok() {
                        let content = crate::text_io::decode_lossy(&bytes);
                        assets.push(DocumentAsset {
                            symbol_id: symbol_id.to_string(),
                            svg: Some(content),
                            png_base64: None,
                        });
                    }
                }
            } else if let Some(symbol_id) = rest.strip_suffix(".png.b64") {
                let mut bytes = Vec::new();
                if let Ok(mut entry) = archive.by_name(&name) {
                    if entry.read_to_end(&mut bytes).is_ok() {
                        let content = crate::text_io::decode_lossy(&bytes);
                        assets.push(DocumentAsset {
                            symbol_id: symbol_id.to_string(),
                            svg: None,
                            png_base64: Some(content),
                        });
                    }
                }
            }
        }
    }

    Ok(LoadedDocument {
        title,
        content,
        plain_text,
        settings,
        assets,
        preferences,
        format_version: version,
        warnings,
        path: path.to_string_lossy().to_string(),
        layout,
        universal,
    })
}

fn read_json_entry<T: serde::de::DeserializeOwned>(
    archive: &mut ZipArchive<File>,
    name: &str,
) -> Option<T> {
    let mut bytes = Vec::new();
    archive.by_name(name).ok()?.read_to_end(&mut bytes).ok()?;
    serde_json::from_str(&crate::text_io::decode_lossy(&bytes)).ok()
}

fn write_entry(
    zip: &mut ZipWriter<File>,
    name: &str,
    content: &str,
    options: SimpleFileOptions,
) -> Result<(), String> {
    zip.start_file(name, options).map_err(|e| format!("creazione {name}: {e}"))?;
    zip.write_all(content.as_bytes())
        .map_err(|e| format!("scrittura {name}: {e}"))?;
    Ok(())
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DocumentPayload;

    fn payload() -> DocumentPayload {
        DocumentPayload {
            title: "La mia giornata".to_string(),
            content: serde_json::json!({"type": "doc", "content": []}),
            plain_text: "Il bambino mangia una pesca.".to_string(),
            settings: serde_json::json!({"mode": "sopra"}),
            assets: vec![DocumentAsset {
                symbol_id: "core.fruit.peach".to_string(),
                svg: Some("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"></svg>".to_string()),
                png_base64: None,
            }],
            universal: Some(serde_json::json!({
                "schema_version": 1,
                "id": "doc-test",
                "title": "La mia giornata",
                "kind": "mixed",
                "pages": []
            })),
            preferences: vec![DocumentPreference {
                unit_key: "p1:4".to_string(),
                symbol_id: Some("core.fruit.peach".to_string()),
                concept_id: Some("fruit.peach".to_string()),
                locked: true,
                hidden: false,
                modifiers: Default::default(),
            }],
            layout: Some(serde_json::json!({
                "schemaVersion": 1,
                "documentType": "visual_schedule",
                "elements": []
            })),
        }
    }

    #[test]
    fn editor_copy_preserves_nonempty_credits_and_manual_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.caadoc");
        let copy = dir.path().join("copy.caadoc");
        let data = payload();
        let credits = json!([{"symbol_id":"core.fruit.peach","author":"Test","extra":["note"]}]);
        save_extended(&source, &data, &credits, |_| Ok(()),Some((&json!({"extra":42}),&json!({"extra":"ok"})))).unwrap();
        let loaded = load(&source).unwrap();
        save_editor(&source, &copy, loaded, data.universal.clone().unwrap(), vec![]).unwrap();
        let actual = load(&copy).unwrap();
        assert_eq!(actual.assets[0].svg, data.assets[0].svg);
        assert!(actual.preferences[0].locked);
        let mut archive = ZipArchive::new(File::open(copy).unwrap()).unwrap();
        let saved: serde_json::Value = read_json_entry(&mut archive, "licenses.json").unwrap();
        assert_eq!(saved, credits);
        assert_eq!(read_json_entry::<serde_json::Value>(&mut archive,"manifest.json").unwrap()["extra"],42);
        assert_eq!(read_json_entry::<serde_json::Value>(&mut archive,"document.json").unwrap()["extra"],"ok");
    }

    #[test]
    fn interrupted_save_preserves_previous_document() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.caadoc");
        let mut data = payload();
        save(&path, &data, &[]).unwrap();
        let original = std::fs::read(&path).unwrap();
        data.plain_text = "Nuova versione".into();
        for failure in ["manifest.json", "document.json", "preferences.json", "licenses.json",
                        "plain.txt", "assets/symbols/core.fruit.peach.svg", "finish"] {
            let result = save_checked(&path, &data, &[] as &[AttributionEntry], |name| {
                if name == failure { Err("errore simulato".into()) } else { Ok(()) }
            });
            assert!(result.is_err(), "{failure}");
            assert_eq!(std::fs::read(&path).unwrap(), original);
            assert!(load(&path).unwrap().preferences[0].locked);
            assert!(!path.with_extension("caadoc.tmp").exists());
        }
        save(&path, &data, &[]).unwrap();
        assert_eq!(load(&path).unwrap().plain_text, data.plain_text);
    }

    #[test]
    fn duplicate_asset_entry_does_not_replace_valid_document() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.caadoc");
        let mut data = payload();
        save(&path, &data, &[]).unwrap();
        let original = std::fs::read(&path).unwrap();
        data.assets.push(data.assets[0].clone());
        let error = save(&path, &data, &[]).unwrap_err();
        assert!(error.contains("assets/symbols/core.fruit.peach.svg"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(!path.with_extension("caadoc.tmp").exists());
    }

    #[test]
    fn concurrent_save_cannot_truncate_another_writer() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.caadoc");
        save_checked(&path, &payload(), &[] as &[AttributionEntry], |name| {
            if name == "document.json" {
                assert!(save(&path, &payload(), &[]).is_err());
            }
            Ok(())
        }).unwrap();
        assert_eq!(load(&path).unwrap().plain_text, payload().plain_text);
    }

    #[test]
    fn roundtrip_preserves_text_assets_and_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.caadoc");
        save(&path, &payload(), &[]).unwrap();
        assert!(path.exists());
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.title, "La mia giornata");
        assert_eq!(loaded.plain_text, "Il bambino mangia una pesca.");
        assert_eq!(loaded.assets.len(), 1);
        assert_eq!(loaded.preferences.len(), 1);
        assert_eq!(loaded.format_version, FORMAT_VERSION);
        assert_eq!(
            loaded.layout.as_ref().unwrap()["documentType"],
            "visual_schedule"
        );
        assert_eq!(loaded.universal.as_ref().unwrap()["id"], "doc-test");
    }

    #[test]
    fn png_assets_are_saved_and_loaded_without_svg_wrapper() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("png.caadoc");
        let mut data = payload();
        data.assets = vec![DocumentAsset {
            symbol_id: "arasaac.picto.2359".to_string(),
            svg: None,
            png_base64: Some("iVBORw0KGgo=".to_string()),
        }];
        save(&path, &data, &[]).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.assets.len(), 1);
        assert!(loaded.assets[0].svg.is_none());
        assert_eq!(
            loaded.assets[0].png_base64.as_deref(),
            Some("iVBORw0KGgo=")
        );
    }

    #[test]
    fn free_board_and_communication_actions_survive_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("free.caadoc");
        let mut data = payload();
        data.layout = Some(serde_json::json!({
            "schema_version": 1,
            "document_type": "free_board",
            "title": "Progetto libero",
            "layout": { "kind": "grid", "columns": 3, "rows": 2, "gap_mm": 3 },
            "elements": [{
                "id": "c1",
                "kind": "symbol",
                "label": "Parla",
                "spoken_text": "Voglio parlare",
                "action": { "type": "speak", "target_page": null },
                "page": 0, "row": 0, "column": 0
            }]
        }));
        save(&path, &data, &[]).unwrap();
        let loaded = load(&path).unwrap();
        let layout = loaded.layout.unwrap();
        assert_eq!(layout["document_type"], "free_board");
        assert_eq!(layout["elements"][0]["action"]["type"], "speak");
        assert_eq!(layout["elements"][0]["spoken_text"], "Voglio parlare");
    }

    #[test]
    fn v1_document_without_layout_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.caadoc");
        let file = File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("manifest.json", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(format!("{{\"format\":\"{FORMAT_NAME}\",\"version\":1}}").as_bytes())
            .unwrap();
        zip.start_file("document.json", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            br#"{"title":"Vecchio","content":{"type":"doc"},"plain_text":"Ciao","settings":{}}"#,
        )
        .unwrap();
        zip.finish().unwrap();

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.title, "Vecchio");
        assert_eq!(loaded.format_version, 1);
        assert!(loaded.layout.is_none());
        assert!(loaded.warnings.iter().any(|w| w.contains("preferenze")));
    }

    #[test]
    fn atomic_save_leaves_no_tmp_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("atomic.caadoc");
        save(&path, &payload(), &[]).unwrap();
        assert!(!path.with_extension("caadoc.tmp").exists());
    }

    #[test]
    fn rejects_non_caadoc_zip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("other.zip");
        let file = File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("hello.txt", SimpleFileOptions::default()).unwrap();
        zip.write_all(b"hello").unwrap();
        zip.finish().unwrap();
        assert!(load(&path).is_err());
    }
}

/// Mantiene crediti, preferenze e asset incorporati anche quando la GUI
/// restituisce solo il modello universale.
pub(crate) fn save_editor(
    source: &Path,
    path: &Path,
    loaded: LoadedDocument,
    universal: serde_json::Value,
    additions: Vec<DocumentAsset>,
) -> Result<(), String> {
    if !loaded.warnings.is_empty() {
        return Err(loaded.warnings.join(", "));
    }
    let mut archive = ZipArchive::new(File::open(source).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let credits: serde_json::Value = serde_json::from_str(&entry_text(&mut archive, "licenses.json")?)
        .map_err(|e| format!("Licenze illeggibili: {e}"))?;
    let known = ["manifest.json", "document.json", "plain.txt", "licenses.json", "preferences.json"];
    if archive.len() != known.len() + loaded.assets.len()
        || known.iter().any(|name| archive.by_name(name).is_err())
    {
        return Err("Archivio con voci aggiuntive o mancanti: modifica sospesa".into());
    }
    let original_manifest: serde_json::Value = read_json_entry(&mut archive,"manifest.json").ok_or("Manifest illeggibile")?;
    let original_document: serde_json::Value = read_json_entry(&mut archive,"document.json").ok_or("Documento illeggibile")?;
    drop(archive);
    let mut assets = loaded.assets;
    for asset in additions {
        if let Some(old) = assets.iter().find(|old| old.symbol_id == asset.symbol_id) {
            if old.svg != asset.svg || old.png_base64 != asset.png_base64 {
                return Err(format!("Asset in conflitto con l’originale: {}", asset.symbol_id));
            }
        } else {
            assets.push(asset);
        }
    }
    let payload = DocumentPayload {
        title: loaded.title,
        content: loaded.content,
        plain_text: loaded.plain_text,
        settings: loaded.settings,
        assets,
        preferences: loaded.preferences,
        layout: loaded.layout,
        universal: Some(universal),
    };
    save_extended(path, &payload, &credits, |_| Ok(()), Some((&original_manifest,&original_document))).map(|_| ())
}
