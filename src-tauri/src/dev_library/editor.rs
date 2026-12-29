//! Una proposta ricalcolata sotto blocco prima dell'approvazione.
//! L'archivio dei ritirati è parte del catalogo, i file rimangono al loro posto.
use super::*;
use crate::universal::{self, DocumentCommand};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Add {
        source: PathBuf,
        folder: String,
        category_id: String,
        subcategory_id: String,
        #[serde(default)]
        category_name: String,
        #[serde(default)]
        subcategory_name: String,
    },
    Replace {
        path: String,
        source: PathBuf,
    },
    Edit {
        path: String,
        commands: Vec<DocumentCommand>,
    },
    Retire {
        path: String,
    },
    Restore {
        path: String,
    },
}

fn fingerprint(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Sha256::digest(bytes).to_vec())
}

fn check_references(
    resources: &Path,
    manifest: &LibraryManifest,
    target: &LibraryEntry,
) -> Result<(), String> {
    let mut links = package::incoming(resources, manifest, &target.id)?;
    for entry in &manifest.entries {
        if entry.id == target.id {
            continue;
        }
        let doc = universal::load_from_caadoc(&resolve_existing(resources, &entry.path)?)?;
        for element in doc.pages.iter().flat_map(|p| &p.elements) {
            let cells = element
                .grid
                .iter()
                .flat_map(|g| &g.cells)
                .filter_map(|c| c.action.as_ref());
            for action in element.action.iter().chain(cells) {
                if let Some(link) = &action.target_document {
                    if link == &target.id
                        || link == &target.path
                        || Path::new(link).file_name() == Path::new(&target.path).file_name()
                    {
                        links.push(format!("{} · {}", entry.title, element.id));
                    }
                }
            }
        }
    }
    if !links.is_empty() {
        return Err(format!(
            "Collegamenti in ingresso da correggere: {}",
            links.join(", ")
        ));
    }
    Ok(())
}

pub(crate) fn retired(engine: &Engine) -> Result<Value, String> {
    ensure_enabled()?;
    let manifest = read_manifest(&engine.paths.resources_dir)?;
    Ok(json!(manifest.retired))
}

pub(crate) fn run(engine: &Engine, request: &Value, commit: bool) -> Result<Value, String> {
    let resources = &engine.paths.resources_dir;
    check_editor_root(resources)?;
    if !commit {
        return review(resources, request, false);
    }
    if request["confirm"] != true {
        return Err("Conferma richiesta".into());
    }
    let change = &request["change"];
    let op = change["op"].as_str().ok_or("Operazione assente")?;
    let paths = if op == "package" {
        vec![package::FILE.to_string()]
    } else if let Some(edits) = change["edits"].as_array() {
        edits
            .iter()
            .filter_map(|e| e["path"].as_str().map(String::from))
            .collect()
    } else if let Some(path) = change["path"].as_str() {
        vec![path.to_string()]
    } else {
        vec![review(resources, request, false)?["path"]
            .as_str()
            .ok_or("Percorso assente")?
            .into()]
    };
    let (id, mut out) = generation::publish(resources, op, paths, None, |stage| {
        review(stage, request, true)
    })?;
    if let Some(relative) = out["entry"]["path"].as_str() {
        out["path"] = json!(resources.join(relative));
    }
    out["generation"] = json!(id);
    Ok(out)
}

fn review(resources: &Path, request: &Value, commit: bool) -> Result<Value, String> {
    if request["change"]["op"] == "package" {
        return package::review(resources, request, commit);
    }
    let edition = request["change"]["op"] == "edition";
    if !edition && request["change"]["op"] != "batch" {
        return single(resources, request, commit);
    }
    let edits = request["change"]["edits"].as_array().ok_or("Serve edits")?;
    // Un’edizione riunisce solo modifiche a tutti i materiali già attivi.
    // Nessuna importazione o sostituzione di file e nessuna decisione sui diritti.
    let mut hash = Sha256::new();
    let version = if edition {
        let version = request["change"]["version"]
            .as_str()
            .ok_or("Serve la versione")?;
        let catalog = read_manifest(resources)?;
        if edits.is_empty()
            || edits.len() != catalog.entries.len()
            || edits.len() > 500
            || catalog.packages.is_empty()
            || !catalog.retired.is_empty()
            || catalog.report.get("package_requirements").is_some()
        {
            return Err("Serve un catalogo completo senza ritiri o requisiti da rigenerare".into());
        }
        if !version.split('.').all(|n| {
            !n.is_empty() && n.bytes().all(|v| v.is_ascii_digit()) && n.parse::<u64>().is_ok()
        }) || catalog
            .packages
            .iter()
            .any(|p| !crate::library_packages::is_newer(version, &p.version))
        {
            return Err("Usa una versione numerica successiva per tutti i pacchetti".into());
        }
        hash.update(b"edition:");
        hash.update(version.as_bytes());
        Some(version)
    } else {
        None
    };
    if !edition && !(1..=50).contains(&edits.len()) {
        return Err("Da 1 a 50 materiali per lotto".into());
    }
    let mut seen = std::collections::HashSet::new();
    let mut previews = Vec::new();
    for edit in edits {
        let path = edit["path"].as_str().ok_or("Serve path")?;
        if edit["op"] != "edit" || !seen.insert(path) {
            return Err("Usa una sola operazione edit per materiale".into());
        }
        let mut preview = single(resources, &json!({"change":edit}), false)?;
        hash.update(preview["revision"].as_str().ok_or("Revisione assente")?);
        if edition {
            // Le pagine complete sono state esaminate nei singoli lotti.
            if let Some(fields) = preview.as_object_mut() {
                fields.remove("page_svgs");
            }
        }
        if commit {
            preview.take();
        } else {
            previews.push(preview);
        }
    }
    let revision = format!("{:x}", hash.finalize());
    if !commit {
        return Ok(json!({"saved":false,"revision":revision,"items":previews}));
    }
    if request["revision"] != revision {
        return Err("Lotto cambiato. Ripetere l’anteprima.".into());
    }
    // La revisione del catalogo cambia dopo ogni modifica nella sola copia privata.
    let mut entries = Vec::new();
    for edit in edits {
        let mut child = json!({"change":edit,"confirm":true});
        child["revision"] = single(resources, &child, false)?["revision"].clone();
        entries.push(single(resources, &child, true)?["entry"].clone());
    }
    if let Some(value) = version {
        let mut catalog = read_manifest(resources)?;
        catalog.generated_at = crate::util::now_iso();
        for package in &mut catalog.packages {
            package.version = value.to_string();
            package.updated_at = catalog.generated_at.clone();
        }
        write_manifest(resources, &catalog)?;
    }
    Ok(json!({"saved":true,"entries":entries}))
}

fn single(resources: &Path, request: &Value, commit: bool) -> Result<Value, String> {
    let change = request.get("change").ok_or("Serve change")?;
    let operation: Change =
        serde_json::from_value(change.clone()).map_err(|e| format!("Proposta non valida: {e}"))?;
    let mut hash = Sha256::new();
    hash.update(generation::current(resources)?);
    hash.update(fingerprint(&manifest_path(resources))?);
    hash.update(Sha256::digest(change.to_string().as_bytes()));
    let mut manifest = read_manifest(resources)?;
    let mut previous = None;
    let mut destination = None;
    let mut material = None;
    let mut index = None;
    let source = match &operation {
        Change::Add {
            source,
            folder,
            category_id,
            subcategory_id,
            ..
        } => {
            if !matches!(folder.as_str(), "boards" | "templates")
                || category_id.trim().is_empty()
                || subcategory_id.trim().is_empty()
            {
                return Err("Indicare cartella, pacchetto e sottocategoria".into());
            }
            if !manifest.packages.iter().any(|pkg| &pkg.id == category_id)
                && !manifest
                    .entries
                    .iter()
                    .any(|e| &e.category_id == category_id)
            {
                return Err("Pacchetto inesistente".into());
            }
            Some(source)
        }
        Change::Replace { path, .. }
        | Change::Retire { path }
        | Change::Restore { path }
        | Change::Edit { path, .. } => {
            let restoring = matches!(operation, Change::Restore { .. });
            let entries = if restoring {
                &manifest.retired
            } else {
                &manifest.entries
            };
            let i = entries
                .iter()
                .position(|e| &e.path == path)
                .ok_or("Voce non presente nello stato richiesto")?;
            let entry = &entries[i];
            let file = resolve_existing(resources, path)?;
            check_descendant(resources, &resources.join(path))?;
            checked_preview(resources, entry)?;
            hash.update(fingerprint(&file)?);
            let doc = universal::load_from_caadoc(&file)?;
            previous = Some(doc.title.clone());
            index = Some(i);
            destination = Some(path.clone());
            match &operation {
                Change::Retire { .. } => {
                    check_references(resources, &manifest, entry)?;
                    material = Some(doc);
                    None
                }
                Change::Replace { source, .. } => {
                    if doc
                        .pages
                        .iter()
                        .flat_map(|p| &p.elements)
                        .any(|el| el.locked)
                    {
                        return Err(
                            "Il materiale contiene elementi bloccati. Crea una copia separata."
                                .into(),
                        );
                    }
                    Some(source)
                }
                Change::Edit { commands, .. } => {
                    if commands.is_empty() || commands.len() > 500 {
                        return Err("Servono da 1 a 500 comandi".into());
                    }
                    let result = universal::apply_transaction(&doc, commands)?;
                    check_locked(&doc, &result.document)?;
                    material = Some(result.document);
                    None
                }
                _ => {
                    material = Some(doc);
                    None
                }
            }
        }
    };
    if let Some(source) = source {
        if source.extension().and_then(|v| v.to_str()) != Some("caadoc") {
            return Err("Scegli un file .caadoc".into());
        }
        hash.update(fingerprint(source)?);
        let doc = universal::load_from_caadoc(source)?;
        if let Change::Add { folder, .. } = &operation {
            let (_, relative) = new_target(resources, &manifest, folder, &doc)?;
            hash.update(relative.as_bytes());
            destination = Some(relative);
        }
        material = Some(doc);
    }
    let doc = material.ok_or("Nessun documento da verificare")?;
    universal::validate(&doc)?;
    let rendered = doc.render()?;
    let revision = format!("{:x}", hash.finalize());
    let path = destination.ok_or("Destinazione non definita")?;
    if !commit {
        let svg = rendered
            .pages
            .iter()
            .map(universal::render_page_svg)
            .collect::<Vec<_>>();
        return Ok(
            json!({"revision":revision,"path":path,"title":doc.title,"previous_title":previous,
            "pages":doc.pages.len(),"elements":doc.pages.iter().map(|p|p.elements.len()).sum::<usize>(),
            "warnings":rendered.warnings,"page_svgs":svg,"saved":false}),
        );
    }
    if request["confirm"] != true || request["revision"].as_str() != Some(revision.as_str()) {
        return Err("Conferma mancante o revisione cambiata. Ripetere l’anteprima.".into());
    }
    let result = match operation {
        Change::Add {
            source,
            folder,
            category_id,
            subcategory_id,
            category_name,
            subcategory_name,
        } => add_document(
            resources,
            &source,
            &folder,
            &category_id,
            &subcategory_id,
            &category_name,
            &subcategory_name,
        )?,
        Change::Replace { source, .. } => replace_document(resources, &path, &source)?,
        Change::Edit { .. } => save_document(resources, &doc, &path)?,
        Change::Retire { .. } | Change::Restore { .. } => {
            let i = index.ok_or("Indice mancante")?;
            let entry = if matches!(operation, Change::Retire { .. }) {
                let entry = manifest.entries.remove(i);
                manifest.retired.push(entry.clone());
                entry
            } else {
                let entry = manifest.retired.remove(i);
                if manifest
                    .entries
                    .iter()
                    .any(|e| e.id == entry.id || e.path == entry.path)
                {
                    return Err("Conflitto con una voce già attiva".into());
                }
                manifest.entries.push(entry.clone());
                entry
            };
            manifest.generated_at = crate::util::now_iso();
            write_manifest(resources, &manifest)?;
            DevSaveResult { entry, path }
        }
    };
    Ok(json!({"saved":true,"entry":result.entry,"path":result.path}))
}
