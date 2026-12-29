//! Pubblicazione editoriale. Solo lo scambio atomico rende visibile il nuovo albero.
//! La cartella scambiata conserva la revisione precedente anche dopo un riavvio.
use super::*;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Write};

pub(super) const HISTORY: &str = ".editor-history";
const CURRENT: &str = ".editor-generation";
type Result<T> = std::result::Result<T, String>;
fn err(e: io::Error) -> String {
    format!("Archivio revisioni: {e}")
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: String,
    parent: String,
    date: String,
    operation: String,
    paths: Vec<String>,
    before: String,
    after: String,
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit())
}

pub(crate) fn current(resources: &Path) -> Result<String> {
    let path = library_root(resources).join(CURRENT);
    check_descendant(resources, &path)?;
    match fs::read_to_string(path) {
        Ok(id) if valid_id(&id) => Ok(id),
        Ok(_) => Err("Generazione editoriale non valida".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(err(e)),
    }
}

struct HistoryLock(File);

#[cfg(unix)]
impl Drop for HistoryLock {
    fn drop(&mut self) {
        use std::os::fd::AsRawFd;
        // SAFETY: fd ancora aperto. Rilascia anche se un processo in avvio
        // ha temporaneamente ereditato un duplicato prima di exec.
        unsafe {
            libc::flock(self.0.as_raw_fd(), libc::LOCK_UN);
        }
    }
}

fn lock(resources: &Path) -> Result<HistoryLock> {
    check_editor_root(resources)?;
    let legacy = library_root(resources).join(".editor.lock");
    if legacy.try_exists().map_err(err)? || legacy.is_symlink() {
        return Err(
            "Blocco precedente presente. Verificare che il vecchio editor sia chiuso.".into(),
        );
    }
    let history = resources.join(HISTORY);
    check_descendant(resources, &history)?;
    fs::create_dir_all(&history).map_err(err)?;
    let file = File::open(history).map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: il descrittore appartiene a file e resta aperto fino al termine del commit.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(format!(
                "Libreria occupata o blocco non disponibile: {}",
                io::Error::last_os_error()
            ));
        }
    }
    Ok(HistoryLock(file))
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn exchange(a: &Path, b: &Path) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let cpath =
        |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|e| e.to_string());
    let a = cpath(a)?;
    let b = cpath(b)?;
    // SAFETY: stringhe terminate da NUL valide per l'intera chiamata, nessun puntatore in uscita.
    #[cfg(target_os = "macos")]
    let status = unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) };
    #[cfg(target_os = "linux")]
    let status = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            2u32,
        )
    };
    if status != 0 {
        return Err(format!(
            "Scambio atomico non riuscito. Libreria invariata: {}",
            io::Error::last_os_error()
        ));
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn exchange(_: &Path, _: &Path) -> Result<()> {
    Err("Scambio atomico di cartelle non disponibile su questa piattaforma".into())
}

fn walk(path: &Path, dest: Option<&Path>, hash: &mut Sha256, sync: bool) -> Result<()> {
    if path.is_symlink() || !path.is_dir() {
        return Err("Cartella di revisione non valida".into());
    }
    if let Some(dir) = dest {
        fs::create_dir(dir).map_err(err)?;
    }
    let mut entries = fs::read_dir(path)
        .map_err(err)?
        .collect::<io::Result<Vec<_>>>()
        .map_err(err)?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name();
        let data = name.as_encoded_bytes();
        hash.update((data.len() as u64).to_le_bytes());
        hash.update(data);
        let source = e.path();
        let target = dest.map(|d| d.join(&name));
        let ty = e.file_type().map_err(err)?;
        if ty.is_dir() {
            hash.update([0]);
            walk(&source, target.as_deref(), hash, sync)?;
        } else if ty.is_file() {
            reject_shared_file(&source)?;
            if sync {
                File::open(&source)
                    .and_then(|f| f.sync_all())
                    .map_err(err)?;
            }
            hash.update([1]);
            hash.update(Sha256::digest(fs::read(&source).map_err(err)?));
            if let Some(out) = target {
                fs::copy(&source, &out).map_err(err)?;
            }
        } else {
            return Err(format!(
                "Collegamento o file speciale: {}",
                source.display()
            ));
        }
    }
    if sync {
        File::open(path).and_then(|f| f.sync_all()).map_err(err)?;
    }
    hash.update(0u64.to_le_bytes());
    Ok(())
}

fn tree(root: &Path, dest: Option<&Path>) -> Result<String> {
    let mut hash = Sha256::new();
    walk(root, dest, &mut hash, false)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn records(resources: &Path) -> Result<Vec<Record>> {
    check_editor_root(resources)?;
    let mut id = current(resources)?;
    let mut entries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    while !id.is_empty() {
        if !valid_id(&id) || !seen.insert(id.clone()) {
            return Err("Catena delle revisioni non valida".into());
        }
        let file = resources.join(HISTORY).join(&id).join("record.json");
        check_descendant(resources, &file)?;
        let record: Record =
            serde_json::from_slice(&fs::read(file).map_err(err)?).map_err(|e| e.to_string())?;
        if record.id != id {
            return Err("Registro non coerente".into());
        }
        id = record.parent.clone();
        entries.push(record);
    }
    Ok(entries)
}

pub(crate) fn history(engine: &Engine) -> Result<Value> {
    let entries = records(&engine.paths.resources_dir)?;
    Ok(json!({"revision":entries.first().map(|r|&r.id),"entries":entries}))
}

fn write_synced(file: &Path, data: &[u8]) -> Result<()> {
    let mut out = File::create(file).map_err(err)?;
    out.write_all(data)
        .and_then(|_| out.sync_all())
        .map_err(err)
}

pub(crate) fn publish<T>(
    resources: &Path,
    operation: &str,
    paths: Vec<String>,
    restore: Option<(&str, &str)>,
    edit: impl FnOnce(&Path) -> Result<T>,
) -> Result<(String, T)> {
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Err("Redazione transazionale disponibile solo su macOS e Linux".into());
    }
    let history = lock(resources)?;
    let active = library_root(resources);
    let parent = current(resources)?;
    if !parent.is_empty() {
        records(resources)?;
    }
    let mut paths = paths;
    let mut expected = None;
    let mut from = active.clone();
    if let Some((revision, target)) = restore {
        if revision != parent {
            return Err("Cronologia cambiata. Riaprire le revisioni.".into());
        }
        let entries = records(resources)?;
        let head = entries.first().ok_or("Nessuna revisione disponibile")?;
        if tree(&active, None)? != head.after {
            return Err("Modifiche esterne rilevate. Ripristino bloccato.".into());
        }
        let i = entries
            .iter()
            .position(|e| e.id == target)
            .ok_or("Revisione non trovata")?;
        let entry = &entries[i];
        paths = entries[..=i]
            .iter()
            .flat_map(|e| e.paths.iter().cloned())
            .collect();
        paths.sort();
        paths.dedup();
        from = resources.join(HISTORY).join(target).join("library");
        check_descendant(resources, &from)?;
        expected = Some((head.after.clone(), entry.before.clone()));
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let id = format!("{nonce:032x}");
    let stage = resources.join(HISTORY).join(&id);
    fs::create_dir(&stage).map_err(err)?;
    let staged = library_root(&stage);
    let prepare = || {
        let digest = tree(&from, Some(&staged))?;
        if expected.as_ref().is_some_and(|(_, old)| old != &digest)
            || tree(&staged, None)? != digest
        {
            return Err("Copia o snapshot non integro".to_string());
        }
        let before = expected.map(|(base, _)| base).unwrap_or(digest);
        let output = edit(&stage)?;
        read_manifest(&stage)?;
        if restore.is_none() {
            super::package::check_stage(&stage)?;
        }
        write_synced(&staged.join(CURRENT), id.as_bytes())?;
        #[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
        tests::stop("marker");
        let mut verified = Sha256::new();
        walk(&staged, None, &mut verified, true)?;
        let record = Record {
            id: id.clone(),
            parent,
            date: crate::util::now_iso(),
            operation: operation.into(),
            paths,
            before,
            after: format!("{:x}", verified.finalize()),
        };
        write_synced(
            &stage.join("record.json"),
            &serde_json::to_vec(&record).map_err(|e| e.to_string())?,
        )?;
        File::open(&stage).and_then(|f| f.sync_all()).map_err(err)?;
        history.0.sync_all().map_err(err)?;
        if tree(&active, None)? != record.before {
            return Err("Libreria cambiata durante la preparazione".into());
        }
        #[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
        tests::stop("record");
        exchange(&active, &staged)?;
        Ok(output)
    };
    match prepare() {
        Ok(result) => {
            // Una volta scambiata, staged è la copia precedente. Non eliminarla.
            for dir in [resources, stage.as_path()] {
                if let Err(e) = File::open(dir).and_then(|f| f.sync_all()) {
                    return Err(format!("Revisione {id} attiva. Sincronizzazione incerta, verificare la cronologia: {e}"));
                }
            }
            Ok((id, result))
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&stage);
            Err(e)
        }
    }
}

pub(crate) fn rollback(engine: &Engine, params: &Value) -> Result<Value> {
    if params["confirm"] != true {
        return Err("Conferma richiesta".into());
    }
    let revision = params["revision"].as_str().ok_or("Serve revision")?;
    let target = params["target"].as_str().ok_or("Serve target")?;
    let (id, ()) = publish(
        &engine.paths.resources_dir,
        "rollback",
        vec![],
        Some((revision, target)),
        |_| Ok(()),
    )?;
    Ok(json!({"saved":true,"revision":id,"undone_through":target}))
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::*;
    use std::process::Command;

    pub(super) fn stop(point: &str) {
        if std::env::var("CAA_TEST_STOP").as_deref() == Ok(point) {
            std::process::exit(73)
        }
    }

    fn change(stage: &Path) -> Result<()> {
        let root = library_root(stage);
        for (file, value) in [
            ("doc.caadoc", "new"),
            ("preview.svg", "new"),
            ("manifest.json", r#"{"version":2}"#),
        ] {
            write_synced(&root.join(file), value.as_bytes())?;
            stop(file);
        }
        Ok(())
    }

    #[test]
    fn interrupted_generation() {
        let _guard = crate::dev_library::tests::TEST_LOCK.lock().unwrap();
        set_enabled(true);
        if let Some(dir) = std::env::var_os("CAA_TEST_STAGE") {
            publish(Path::new(&dir), "test", vec![], None, change).unwrap();
            stop("published");
            panic!("Punto di arresto non raggiunto");
        }
        for point in [
            "doc.caadoc",
            "preview.svg",
            "manifest.json",
            "marker",
            "record",
            "published",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            let lib = library_root(root);
            fs::create_dir(&lib).unwrap();
            for file in ["doc.caadoc", "preview.svg"] {
                fs::write(lib.join(file), "old").unwrap();
            }
            fs::write(manifest_path(root), r#"{"version":1}"#).unwrap();
            let result = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "dev_library::generation::tests::interrupted_generation",
                ])
                .env("CAA_TEST_STAGE", root)
                .env("CAA_TEST_STOP", point)
                .status()
                .unwrap();
            assert_eq!(result.code(), Some(73));
            let published = point == "published";
            for file in ["doc.caadoc", "preview.svg"] {
                assert_eq!(
                    fs::read_to_string(lib.join(file)).unwrap(),
                    if published { "new" } else { "old" }
                );
            }
            assert_eq!(
                read_manifest(root).unwrap().version,
                if published { 2 } else { 1 }
            );
            assert_eq!(records(root).unwrap().len(), usize::from(published));
            let before = tree(&lib, None).unwrap();
            let failure: Result<_> = publish(root, "test", vec![], None, |stage| {
                change(stage)?;
                Err::<(), _>(err(io::Error::from_raw_os_error(libc::ENOSPC)))
            });
            assert!(failure.is_err());
            assert_eq!(tree(&lib, None).unwrap(), before);
            let held = lock(root).unwrap();
            assert!(lock(root).is_err());
            drop(held);
            drop(lock(root).expect("Blocco non rilasciato"));
        }
        set_enabled(false);
    }
}
