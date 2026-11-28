//! Android stores Tauri bundle resources inside the APK asset filesystem, not
//! as normal paths. The engine uses `std::fs`, so materialize its read-only
//! bundled resources once into app-private storage before initializing it.

use std::fs;
use std::io::{self, Cursor};
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

#[cfg(target_os = "android")]
const EMBEDDED_RESOURCES: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/android-resources.zip"));
const RESOURCE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(target_os = "android")]
pub fn install(data_dir: &Path) -> io::Result<PathBuf> {
    install_from_bytes(data_dir, EMBEDDED_RESOURCES)
}

fn install_from_bytes(data_dir: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let root = data_dir.join("bundled-resources");
    let destination = root.join(RESOURCE_VERSION);
    let marker = destination.join(".complete");

    if marker.is_file()
        && destination.join("dictionaries/it-core.json").is_file()
        && destination.join("symbol-packs/core/manifest.json").is_file()
        && destination.join("library/manifest.json").is_file()
    {
        return Ok(destination);
    }

    fs::create_dir_all(&root)?;
    let staging = root.join(format!(".extracting-{RESOURCE_VERSION}"));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;

    let result = extract(bytes, &staging)
        .and_then(|()| fs::write(staging.join(".complete"), RESOURCE_VERSION));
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

fn extract(bytes: &[u8], destination: &Path) -> io::Result<()> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid path in embedded Android resources",
            ));
        };
        if relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_) | Component::CurDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsafe path in embedded Android resources",
            ));
        }

        let path = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut output = fs::File::create(path)?;
            io::copy(&mut entry, &mut output)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;

    fn test_archive() -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, contents) in [
            ("dictionaries/it-core.json", b"{\"version\":1}".as_slice()),
            ("symbol-packs/core/manifest.json", b"{\"pack\":{}}"),
            ("library/manifest.json", b"{\"documents\":[]}"),
        ] {
            writer
                .start_file(path, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn extracts_resources_without_escaping_destination() {
        let temp = tempdir().unwrap();
        extract(&test_archive(), temp.path()).unwrap();
        assert_eq!(
            fs::read_to_string(temp.path().join("dictionaries/it-core.json")).unwrap(),
            "{\"version\":1}"
        );
    }

    #[test]
    fn installs_versioned_resources_once() {
        let temp = tempdir().unwrap();
        let destination = install_from_bytes(temp.path(), &test_archive()).unwrap();
        let reused = install_from_bytes(temp.path(), &test_archive()).unwrap();
        assert!(destination.join("dictionaries/it-core.json").is_file());
        assert_eq!(reused, destination);
        assert_eq!(
            fs::read_to_string(destination.join(".complete")).unwrap(),
            RESOURCE_VERSION
        );
    }

    #[test]
    fn embedded_bundle_contains_required_app_resources() {
        if option_env!("CAA_ANDROID_RESOURCES_EMBEDDED") != Some("1") {
            return;
        }

        let mut archive = ZipArchive::new(Cursor::new(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/android-resources.zip"
        ))))
        .unwrap();
        for required in [
            "dictionaries/it-core.json",
            "symbol-packs/core/svg/action.carry.svg",
            "library/manifest.json",
        ] {
            assert!(
                archive.by_name(required).is_ok(),
                "missing {required} from embedded Android resources"
            );
        }
    }

    #[test]
    fn installs_embedded_bundle_for_engine_filesystem_access() {
        if option_env!("CAA_ANDROID_RESOURCES_EMBEDDED") != Some("1") {
            return;
        }

        let temp = tempdir().unwrap();
        let destination = install_from_bytes(
            temp.path(),
            include_bytes!(concat!(env!("OUT_DIR"), "/android-resources.zip")),
        )
        .unwrap();
        assert!(destination.join("dictionaries/it-core.json").is_file());
        assert!(destination
            .join("symbol-packs/core/svg/action.carry.svg")
            .is_file());
        assert!(destination.join("library/manifest.json").is_file());
    }
}
