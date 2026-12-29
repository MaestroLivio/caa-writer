//! Dati immutabili per aggiornamento. Il solo punto di attivazione è l'indice atomico.
use super::*;
use crate::dev_library::check_descendant;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Write;

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Snapshot {
    pub index: InstalledIndex,
    pub manifest: LibraryManifest,
    checksums: BTreeMap<String, String>,
    requirements: BTreeMap<String, BTreeMap<String, String>>,
    previous: Option<Previous>,
}
#[derive(Serialize, Deserialize)]
struct Previous {
    path: String,
    sha256: String,
    package_id: String,
    version: String,
}
#[derive(Default, Serialize, Deserialize)]
pub(super) struct State {
    pub active: Snapshot,
    revision: String,
    versions: BTreeMap<String, String>,
}

fn pointer(data: &Path) -> PathBuf {
    library_root(data).join(".package-state.json")
}
fn json<T: serde::de::DeserializeOwned + Default>(data: &Path, path: &Path) -> Result<T> {
    check_descendant(data, path)?;
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|e| format!("Indice {} non valido: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(err(e)),
    }
}
pub(super) fn read(data: &Path) -> Result<State> {
    let path = pointer(data);
    if path.try_exists().map_err(err)? || path.is_symlink() {
        return json(data, &path);
    }
    let mut state = State::default();
    state.active.index = json(data, &installed_path(data))?;
    state.active.manifest = json(data, &overlay_manifest_path(data))?;
    Ok(state)
}
pub(super) fn undo_info(s: &State) -> Option<RollbackInfo> {
    s.active.previous.as_ref().map(|p| RollbackInfo {
        revision: s.revision.clone(),
        id: p.package_id.clone(),
        version: p.version.clone(),
    })
}

fn lock(data: &Path) -> Result<File> {
    let root = library_root(data);
    let path = root.join(".package-update.lock");
    check_descendant(data, &path)?;
    fs::create_dir_all(&root).map_err(err)?;
    let mut options = fs::OpenOptions::new();
    options.create(true).read(true).write(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    let file = options.open(path).map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: descrittore valido e mantenuto aperto per l'intera transazione.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err("Aggiornamento già in corso".into());
        }
    }
    Ok(file)
}

#[cfg(unix)]
fn available(root: &Path) -> Result<u64> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(root.as_os_str().as_bytes()).map_err(err)?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: path termina con NUL, il buffer viene letto solo in caso di successo.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return Err(err(std::io::Error::last_os_error()));
    }
    let s = unsafe { stats.assume_init() };
    Ok((s.f_bavail as u64).saturating_mul(s.f_frsize as u64))
}
#[cfg(windows)]
fn available(root: &Path) -> Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            free: *mut u64,
            total: *mut u64,
            physical: *mut u64,
        ) -> i32;
    }
    let path: Vec<_> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0u64;
    // SAFETY: percorso UTF-16 terminato e puntatore scrivibile, altri output facoltativi.
    if unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(err(std::io::Error::last_os_error()));
    }
    Ok(free)
}
#[cfg(not(any(windows, unix)))]
fn available(_: &Path) -> Result<u64> {
    Err("Misura dello spazio non disponibile".into())
}

fn quota(free: u64, bytes: u64, metadata: u64) -> Result<()> {
    let needed = bytes
        .saturating_add(metadata.saturating_mul(3))
        .saturating_add(4 * 1024 * 1024);
    if free < needed {
        return Err(format!(
            "Spazio insufficiente. Servono {needed} byte, disponibili {free}"
        ));
    }
    Ok(())
}
fn sync_dir(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(dir).and_then(|f| f.sync_all()).map_err(err)?;
    Ok(())
}
fn write_new(data: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf> {
    let path = safe_target(data, name)?;
    let parent = path.parent().ok_or("Cartella assente")?;
    fs::create_dir_all(parent).map_err(err)?;
    let mut file = File::create_new(&path).map_err(err)?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(err)?;
    sync_dir(parent)?;
    Ok(path)
}
fn activate(data: &Path, s: &mut State) -> Result<()> {
    let root = library_root(data);
    let mut tmp = tempfile::NamedTempFile::new_in(&root).map_err(err)?;
    s.revision = digest(&serde_json::to_vec(&s).map_err(err)?);
    serde_json::to_writer(&mut tmp, &s).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    check_descendant(data, &pointer(data))?;
    tmp.persist(pointer(data)).map_err(err)?;
    sync_dir(&root)
}
fn verify(data: &Path, s: &Snapshot) -> Result<()> {
    for (name, expected) in &s.checksums {
        let path = safe_target(data, name)?;
        if digest(&fs::read(path).map_err(err)?) != *expected {
            return Err(format!("File modificato nel profilo: {name}. Conserva una copia personale prima di procedere."));
        }
    }
    Ok(())
}

pub(super) fn dependencies(s: &Snapshot, bundled: &LibraryManifest) -> Result<()> {
    for (owner, deps) in &s.requirements {
        for (id, min) in deps {
            let version = s.index.packages.get(id).map(|p| &p.version).or_else(|| {
                bundled
                    .packages
                    .iter()
                    .find(|p| p.id == *id)
                    .map(|p| &p.version)
            });
            if id == owner || version.is_none_or(|v| is_newer(min, v)) {
                return Err(format!(
                    "{owner} richiede il pacchetto {id} versione {min} o successiva"
                ));
            }
        }
    }
    Ok(())
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Requirements {
    pub min_engine: String,
    pub dependencies: BTreeMap<String, String>,
    pub sha256: BTreeMap<String, String>,
}
pub(super) fn requirements(manifest: &LibraryManifest, id: &str) -> Result<Requirements> {
    if manifest.version > 2 {
        return Err("Versione catalogo non supportata".into());
    }
    let Some(all) = manifest.report.get("package_requirements") else {
        return Ok(Requirements::default());
    };
    let Some(value) = all
        .as_object()
        .ok_or("Requisiti pacchetti non validi")?
        .get(id)
    else {
        return Ok(Requirements::default());
    };
    let r: Requirements = serde_json::from_value(value.clone()).map_err(err)?;
    let numeric = |s: &str| {
        s.split('.')
            .all(|n| !n.is_empty() && n.parse::<u64>().is_ok())
    };
    if !r.min_engine.is_empty()
        && (!numeric(&r.min_engine) || is_newer(&r.min_engine, env!("CARGO_PKG_VERSION")))
    {
        return Err(format!(
            "È richiesta la versione {} di CAA Writer",
            r.min_engine
        ));
    }
    if !r.dependencies.values().all(|v| numeric(v)) {
        return Err("Revisione dipendenza non valida".into());
    }
    Ok(r)
}

pub(super) fn install(
    data: &Path,
    bundled: &LibraryManifest,
    package: &LibraryPackage,
    entries: &[LibraryEntry],
    files: &[(String, Vec<u8>)],
    previews: &[(String, Vec<u8>)],
    source: &str,
    confirm: bool,
    req: Requirements,
) -> Result<LibraryPackageUpdate> {
    if entries.is_empty()
        || entries.len() != files.len()
        || package.id.is_empty()
        || package.version.is_empty()
        || (package.documents != 0 && package.documents != entries.len())
    {
        return Err("Pacchetto vuoto o incompleto".into());
    }
    let _guard = lock(data)?;
    let mut s = read(data)?;
    let snap = &mut s.active;
    if let Some(old) = snap.index.packages.get(&package.id) {
        if !confirm {
            return Err("Per sostituire un pacchetto installato serve conferma".into());
        }
        if is_newer(&old.version, &package.version) {
            return Err("Versione precedente. Usa il ripristino.".into());
        }
    }
    if bundled
        .packages
        .iter()
        .any(|p| p.id == package.id && is_newer(&p.version, &package.version))
    {
        return Err("Versione precedente alla copia inclusa".into());
    }
    let mut hashes = BTreeMap::new();
    let mut bytes = 0u64;
    for (name, content) in files.iter().chain(previews) {
        safe_target(data, name)?;
        let sha = digest(content);
        if (!req.sha256.is_empty() && req.sha256.get(name) != Some(&sha))
            || hashes.insert(name.clone(), sha).is_some()
        {
            return Err(format!("Impronta errata o percorso duplicato: {name}"));
        }
        bytes += content.len() as u64;
    }
    if !req.sha256.is_empty() && req.sha256 != hashes {
        return Err("Elenco impronte incompleto".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for (e, (name, _)) in entries.iter().zip(files) {
        if e.category_id != package.id
            || e.path != *name
            || e.id.is_empty()
            || !ids.insert(&e.id)
            || snap
                .manifest
                .entries
                .iter()
                .chain(&bundled.entries)
                .any(|existing| existing.id == e.id && existing.category_id != package.id)
        {
            return Err(format!("Identificativo o percorso incompatibile: {}", e.id));
        }
    }
    let key = serde_json::to_string(&(&package.id, &package.version)).map_err(err)?;
    let signature = digest(
        &serde_json::to_vec(&(
            package,
            entries,
            &hashes,
            &req.dependencies,
            &req.min_engine,
        ))
        .map_err(err)?,
    );
    if s.versions.get(&key).is_some_and(|v| *v != signature) {
        return Err("Contenuto cambiato a parità di versione".into());
    }
    verify(data, snap)?;
    if s.versions.contains_key(&key)
        && snap
            .index
            .packages
            .get(&package.id)
            .is_some_and(|p| p.version == package.version)
    {
        dependencies(snap, bundled)?;
        return Ok(LibraryPackageUpdate {
            id: package.id.clone(),
            version: package.version.clone(),
            source: source.into(),
            copied: 0,
            bytes: 0,
            updated: false,
            message: "Versione già attiva e verificata.".into(),
        });
    }
    let old = serde_json::to_vec(snap).map_err(err)?;
    snap.requirements
        .insert(package.id.clone(), req.dependencies);
    dependencies(snap, bundled)?;
    quota(available(&library_root(data))?, bytes, old.len() as u64)?;
    let stage = tempfile::Builder::new()
        .prefix(".release-")
        .tempdir_in(library_root(data))
        .map_err(err)?;
    let dir = stage
        .path()
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Generazione non valida")?;
    let prefix = format!("library/{dir}");
    let previous = format!("{prefix}/previous.json");
    write_new(data, &previous, &old)?;
    let mut remap = BTreeMap::new();
    for (i, (name, content)) in files.iter().chain(previews).enumerate() {
        let is_doc = i < files.len();
        let suffix = if is_doc { "caadoc" } else { "svg" };
        let target = format!("{prefix}/{i}.{suffix}");
        let path = write_new(data, &target, content)?;
        if is_doc {
            let doc = crate::universal::load_from_caadoc(&path)?;
            if doc.id != entries[i].id {
                return Err(format!("ID interno inatteso in {name}"));
            }
        }
        remap.insert(name.clone(), target);
    }
    snap.manifest.entries.retain(|e| {
        if e.category_id != package.id {
            return true;
        }
        snap.checksums.remove(&e.path);
        snap.checksums.remove(&e.preview);
        false
    });
    for mut e in entries.iter().cloned() {
        e.path = remap.get(&e.path).ok_or("Documento assente")?.clone();
        e.preview = remap
            .get(&e.preview)
            .cloned()
            .unwrap_or_else(|| format!("{prefix}/missing.svg"));
        snap.manifest.entries.push(e)
    }
    for (name, target) in remap {
        snap.checksums
            .insert(target, hashes.remove(&name).ok_or("Impronta assente")?);
    }
    snap.manifest.version = 2;
    snap.manifest.generated_at = now_iso();
    snap.manifest.packages.retain(|p| p.id != package.id);
    snap.manifest.packages.push(package.clone());
    snap.index.packages.insert(
        package.id.clone(),
        InstalledPackage {
            version: package.version.clone(),
            updated_at: package.updated_at.clone(),
            documents: entries.len(),
            bytes,
            source: source.into(),
            installed_at: now_iso(),
        },
    );
    dependencies(snap, bundled)?;
    snap.previous = Some(Previous {
        path: previous,
        sha256: digest(&old),
        package_id: package.id.clone(),
        version: package.version.clone(),
    });
    verify(data, snap)?;
    s.versions.insert(key, signature);
    sync_dir(&library_root(data))?;
    let _published = stage.keep();
    #[cfg(test)]
    if std::env::var_os("CAA_TEST_INTERRUPT_INSTALL").as_deref() == Some(data.as_os_str()) {
        std::process::exit(86);
    }
    activate(data, &mut s)?;
    Ok(LibraryPackageUpdate {
        id: package.id.clone(),
        version: package.version.clone(),
        source: source.into(),
        copied: files.len(),
        bytes,
        updated: true,
        message: format!(
            "{} · versione {} attiva. {} documenti verificati.",
            package.name,
            package.version,
            files.len()
        ),
    })
}

pub fn rollback(
    resources: &Path,
    data: &Path,
    revision: &str,
    confirm: bool,
) -> Result<RollbackInfo> {
    if !confirm {
        return Err("Conferma richiesta per il ripristino".into());
    }
    crate::dev_library::check_output(resources, &library_root(data))?;
    let _guard = lock(data)?;
    let mut s = read(data)?;
    if revision != s.revision || revision.is_empty() {
        return Err("La libreria è cambiata. Rileggi lo stato.".into());
    }
    let info = undo_info(&s).ok_or("Nessuna versione da ripristinare")?;
    let prev = s.active.previous.ok_or("Nessuna versione precedente")?;
    let bytes = fs::read(safe_target(data, &prev.path)?).map_err(err)?;
    if digest(&bytes) != prev.sha256 {
        return Err("Indice precedente alterato".into());
    }
    s.active = serde_json::from_slice(&bytes).map_err(err)?;
    verify(data, &s.active)?;
    dependencies(
        &s.active,
        &crate::universal::load_library_manifest(resources),
    )?;
    activate(data, &mut s)?;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preflight() {
        assert!(quota(4096, 4096, 100).is_err());
        let mut m = LibraryManifest::default();
        m.report = serde_json::json!({"package_requirements":{"aac":{"min_engine":"999.0"}}});
        assert!(requirements(&m, "aac").is_err());
        let mut s = Snapshot::default();
        s.requirements
            .insert("aac".into(), BTreeMap::from([("base".into(), "2".into())]));
        assert!(dependencies(&s, &m).is_err());
    }
}
