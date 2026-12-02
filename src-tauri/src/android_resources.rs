//! Android packs the engine's read-only resources inside the APK as asset
//! entries (`assets/dictionaries/...`, `assets/library/...`). The engine uses
//! `std::fs`, so they are materialized once into app-private storage before
//! it starts.
//!
//! They are assets and not `include_bytes!` data because the APK carries one
//! copy for all four ABIs: embedding the same archive in every native library
//! multiplied its size by the number of architectures.

use std::fs;
use std::io::{self, Read, Seek};
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

/// Prefisso degli asset dentro l'APK. Il filtro in `scripts/android_signing.py`
/// fa finire i file di `resources/` in `assets/` con la stessa struttura
/// relativa.
const APK_ASSET_PREFIX: &str = "assets/";

/// Asset dell'APK che non sono risorse del motore: configurazione Tauri e
/// profili di ottimizzazione. Restano nell'APK, non vengono estratti.
const IGNORED_ASSETS: [&str; 2] = ["tauri.conf.json", "dexopt/"];

/// File che devono esistere perché un'estrazione sia considerata completa.
/// Se uno manca, la cartella viene ricostruita invece di essere riusata.
const REQUIRED_FILES: [&str; 3] = [
    "dictionaries/it-core.json",
    "symbol-packs/core/manifest.json",
    "library/manifest.json",
];

const RESOURCE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Estrae le risorse dell'APK in `<data_dir>/bundled-resources/<versione>`.
#[cfg(target_os = "android")]
pub fn install(data_dir: &Path) -> io::Result<PathBuf> {
    let destination = data_dir.join("bundled-resources").join(RESOURCE_VERSION);
    if is_complete(&destination) {
        return Ok(destination);
    }

    let probe = format!("{APK_ASSET_PREFIX}{}", REQUIRED_FILES[0]);
    let mut tried = Vec::new();
    for apk in apk_candidates()? {
        let Ok(file) = fs::File::open(&apk) else {
            continue;
        };
        let Ok(mut archive) = ZipArchive::new(file) else {
            continue;
        };
        // Con le installazioni da App Bundle la libreria nativa può stare in
        // un APK di split: si usa l'APK che contiene davvero le risorse.
        if archive.by_name(&probe).is_err() {
            tried.push(format!("{} (senza {APK_ASSET_PREFIX})", apk.display()));
            continue;
        }
        return install_from_archive(data_dir, archive, APK_ASSET_PREFIX);
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "risorse del motore assenti dagli APK dell'app: {}",
            if tried.is_empty() {
                "nessun APK leggibile".to_string()
            } else {
                tried.join("; ")
            }
        ),
    ))
}

/// Percorsi degli APK dell'app da provare. Con `extractNativeLibs=false` la
/// libreria nativa è mappata direttamente dal file `.apk`, quindi
/// `/proc/self/maps` riporta il percorso dell'APK: è l'unico modo, senza JNI,
/// di leggere gli asset dell'applicazione dal motore Rust.
#[cfg(target_os = "android")]
fn apk_candidates() -> io::Result<Vec<PathBuf>> {
    let maps = fs::read_to_string("/proc/self/maps")?;
    let mut candidates: Vec<PathBuf> = Vec::new();
    for line in maps.lines() {
        // Formato: indirizzo permessi offset dev inode percorso.
        // I primi cinque campi non contengono `/`: il primo `/` apre il
        // percorso, che può a sua volta contenere spazi.
        let Some(start) = line.find('/') else {
            continue;
        };
        let raw = line[start..].trim_end();
        let raw = raw.strip_suffix(" (deleted)").unwrap_or(raw);
        // Le librerie caricate dallo ZIP compaiono come `base.apk!/lib/...`.
        let path = raw.split('!').next().unwrap_or(raw);
        if !path.ends_with(".apk") {
            continue;
        }
        let apk = PathBuf::from(path);
        if let Some(parent) = apk.parent() {
            let base = parent.join("base.apk");
            if base.is_file() && !candidates.contains(&base) {
                candidates.push(base);
            }
        }
        if apk.is_file() && !candidates.contains(&apk) {
            candidates.push(apk);
        }
    }
    if candidates.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "percorso dell'APK non trovato in /proc/self/maps: impossibile leggere le risorse incorporate",
        ));
    }
    Ok(candidates)
}

fn is_complete(destination: &Path) -> bool {
    destination.join(".complete").is_file()
        && REQUIRED_FILES
            .iter()
            .all(|relative| destination.join(relative).is_file())
}

fn install_from_archive<R: Read + Seek>(
    data_dir: &Path,
    mut archive: ZipArchive<R>,
    prefix: &str,
) -> io::Result<PathBuf> {
    let root = data_dir.join("bundled-resources");
    let destination = root.join(RESOURCE_VERSION);
    if is_complete(&destination) {
        return Ok(destination);
    }

    fs::create_dir_all(&root)?;
    let staging = root.join(format!(".extracting-{RESOURCE_VERSION}"));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;

    let result = extract_prefix(&mut archive, prefix, &staging).and_then(|()| {
        fs::write(staging.join(".complete"), RESOURCE_VERSION)
    });
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    if destination.exists() {
        fs::remove_dir_all(&destination)?;
    }
    fs::rename(&staging, &destination)?;
    Ok(destination)
}

fn extract_prefix<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    prefix: &str,
    destination: &Path,
) -> io::Result<()> {
    let mut extracted = 0usize;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let Some(name) = entry.enclosed_name() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "percorso non sicuro nelle risorse Android",
            ));
        };
        let name = name.to_string_lossy().replace('\\', "/");
        let Some(relative) = name.strip_prefix(prefix) else {
            continue;
        };
        if relative.is_empty()
            || IGNORED_ASSETS
                .iter()
                .any(|ignored| relative.starts_with(ignored))
            // Su volumi exFAT macOS crea file AppleDouble `._*` accanto a
            // ogni file: non sono risorse e non vanno estratte.
            || relative.split('/').any(|segment| segment.starts_with("._"))
        {
            continue;
        }
        let relative = Path::new(relative);
        if relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_) | Component::CurDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "percorso non sicuro nelle risorse Android",
            ));
        }

        let path = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = fs::File::create(path)?;
        io::copy(&mut entry, &mut output)?;
        extracted += 1;
    }

    if extracted == 0 {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("nessun asset '{prefix}' nell'APK: build Android incompleta"),
        ));
    }
    for relative in REQUIRED_FILES {
        if !destination.join(relative).is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("risorsa '{relative}' assente negli asset dell'APK"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;

    /// APK minimo con la struttura reale degli asset.
    fn apk_fixture(entries: &[(&str, &[u8])]) -> ZipArchive<Cursor<Vec<u8>>> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, contents) in entries {
            writer
                .start_file(*path, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(contents).unwrap();
        }
        ZipArchive::new(writer.finish().unwrap()).unwrap()
    }

    fn full_apk() -> ZipArchive<Cursor<Vec<u8>>> {
        apk_fixture(&[
            ("assets/tauri.conf.json", b"{}"),
            ("assets/dexopt/baseline.prof", b"dex"),
            (
                "assets/dictionaries/it-core.json",
                b"{\"version\":1}",
            ),
            (
                "assets/symbol-packs/core/manifest.json",
                b"{\"pack\":{}}",
            ),
            (
                "assets/library/manifest.json",
                b"{\"documents\":[]}",
            ),
            (
                "assets/library/boards/un-caso.json",
                b"{\"id\":1}",
            ),
        ])
    }

    #[test]
    fn extracts_resources_from_apk_assets_without_escaping_destination() {
        let temp = tempdir().unwrap();
        let destination =
            install_from_archive(temp.path(), full_apk(), APK_ASSET_PREFIX).unwrap();

        assert_eq!(
            fs::read_to_string(destination.join("dictionaries/it-core.json")).unwrap(),
            "{\"version\":1}"
        );
        assert!(destination
            .join("symbol-packs/core/manifest.json")
            .is_file());
        assert!(destination.join("library/boards/un-caso.json").is_file());
        assert!(!destination.join("tauri.conf.json").exists());
        assert!(!destination.join("dexopt").exists());
        assert_eq!(
            fs::read_to_string(destination.join(".complete")).unwrap(),
            RESOURCE_VERSION
        );
    }

    #[test]
    fn reuses_completed_bundle_without_reading_the_apk_again() {
        let temp = tempdir().unwrap();
        let first = install_from_archive(temp.path(), full_apk(), APK_ASSET_PREFIX).unwrap();

        // Un archivio vuoto non deve essere letto: l'estrazione è completa.
        let second =
            install_from_archive(temp.path(), apk_fixture(&[]), APK_ASSET_PREFIX).unwrap();
        assert_eq!(first, second);
        assert!(second.join("dictionaries/it-core.json").is_file());
    }

    #[test]
    fn rejects_apk_without_engine_assets() {
        let temp = tempdir().unwrap();
        let archive = apk_fixture(&[("assets/tauri.conf.json", b"{}")]);
        let error = install_from_archive(temp.path(), archive, APK_ASSET_PREFIX).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains("assets/"));
        assert!(!temp
            .path()
            .join("bundled-resources")
            .join(RESOURCE_VERSION)
            .exists());
    }

    #[test]
    fn rejects_apk_missing_a_required_resource() {
        let temp = tempdir().unwrap();
        let archive = apk_fixture(&[
            (
                "assets/dictionaries/it-core.json",
                b"{\"version\":1}",
            ),
            (
                "assets/symbol-packs/core/manifest.json",
                b"{\"pack\":{}}",
            ),
        ]);
        let error = install_from_archive(temp.path(), archive, APK_ASSET_PREFIX).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains("library/manifest.json"));
        assert!(!temp
            .path()
            .join("bundled-resources")
            .join(RESOURCE_VERSION)
            .exists());
    }

    #[test]
    fn rejects_unsafe_paths_in_asset_names() {
        let temp = tempdir().unwrap();
        let archive = apk_fixture(&[
            (
                "assets/dictionaries/it-core.json",
                b"{\"version\":1}",
            ),
            ("assets/../evil.json", b"{}"),
        ]);
        let error = install_from_archive(temp.path(), archive, APK_ASSET_PREFIX).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!temp.path().join("bundled-resources/evil.json").exists());
    }
}
