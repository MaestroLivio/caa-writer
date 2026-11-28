use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn collect_files(
    root: &Path,
    current: &Path,
    files: &mut Vec<(PathBuf, PathBuf)>,
) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", current.display());
    let mut entries = fs::read_dir(current)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with("._") {
            continue;
        }
        if entry.file_type()?.is_dir() {
            collect_files(root, &path, files)?;
        } else if entry.file_type()?.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            files.push((path.clone(), path.strip_prefix(root).unwrap().to_path_buf()));
        }
    }
    Ok(())
}

fn bundle_android_resources(out_dir: &Path) -> io::Result<()> {
    let archive_path = out_dir.join("android-resources.zip");
    let target = std::env::var("TARGET").unwrap_or_default();
    let force_android_bundle = std::env::var("CAA_ANDROID_BUNDLE_RESOURCES").as_deref() == Ok("1");
    println!("cargo:rerun-if-env-changed=CAA_ANDROID_BUNDLE_RESOURCES");
    let file = fs::File::create(archive_path)?;
    let mut archive = ZipWriter::new(file);

    if target.contains("android") || force_android_bundle {
        println!("cargo:rustc-env=CAA_ANDROID_RESOURCES_EMBEDDED=1");
        let manifest_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let resources = manifest_dir.join("../resources");
        let mut files = Vec::new();

        for relative in [
            "dictionaries",
            "symbol-packs/core",
            "templates",
            "boards",
            "library/templates",
            "library/boards",
        ] {
            collect_files(&resources, &resources.join(relative), &mut files)?;
        }
        let library_manifest = resources.join("library/manifest.json");
        println!("cargo:rerun-if-changed={}", library_manifest.display());
        files.push((
            library_manifest.clone(),
            library_manifest
                .strip_prefix(&resources)
                .unwrap()
                .to_path_buf(),
        ));
        files.sort_by(|a, b| a.1.cmp(&b.1));

        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        for (source, name) in files {
            archive.start_file(name.to_string_lossy().replace('\\', "/"), options)?;
            let mut input = fs::File::open(source)?;
            io::copy(&mut input, &mut archive)?;
        }
    }

    archive.finish()?;
    Ok(())
}

fn main() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    bundle_android_resources(&out_dir).expect("could not prepare Android app resources");
    tauri_build::build()
}
