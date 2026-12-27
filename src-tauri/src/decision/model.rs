//! Manifest, verifica e installazione del modello Horizon.
//!
//! I pesi non vivono nel repository: vengono installati in
//! `<data-dir>/models/horizon-multilingual-zeroshot-large`.
//! Revisione, hash e dimensioni sono quelli pubblicati su Hugging Face e
//! verificati durante lo sviluppo.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::paths::AppPaths;

pub const MODEL_ID: &str = "horizon-multilingual-zeroshot-large";
pub const REPOSITORY: &str = "Horizon-Labs/multilingual-zeroshot-large";
pub const REVISION: &str = "5ffbaf9e52d2006798df0a9f58f221273868f8cb";
pub const LICENSE: &str = "Apache-2.0";
pub const RUNTIME: &str = "onnxruntime";
pub const RUNTIME_VERSION: &str = "1.20";
pub const TOKENIZER_VERSION: &str = "tokenizers-0.21";
pub const PARAMETERS: u64 = 568_000_000;
pub const QUANTIZED_BYTES: u64 = 1_478_507_418;

/// Cartelle dei modelli precedenti, rimosse dopo un'installazione riuscita.
/// Horizon Large è più grande di circa cinque volte: tenere entrambi i pesi
/// occuperebbe spazio senza alcun beneficio.
pub const LEGACY_MODEL_IDS: &[&str] = &["horizon-multilingual-zeroshot-small"];

pub struct ModelFile {
    pub path: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

pub const FILES: &[ModelFile] = &[
    ModelFile {
        path: "config.json",
        sha256: "7bab607ab5e3abbbd0e0e936ea3101e99b0e7f4c221e8488beeff717979ffc26",
        bytes: 900,
    },
    ModelFile {
        path: "tokenizer.json",
        sha256: "3ee07b0627e1f146993a8171d7823f35beab87e4938b7741bdee0cc315005d91",
        bytes: 17_098_184,
    },
    ModelFile {
        path: "tokenizer_config.json",
        sha256: "a62b2b6784f990259fddef5f16388693a8043be4f69179e6a5257eeb3f9abac4",
        bytes: 444,
    },
    ModelFile {
        path: "special_tokens_map.json",
        sha256: "8c785abebea9ae3257b61681b4e6fd8365ceafde980c21970d001e834cf10835",
        bytes: 964,
    },
    ModelFile {
        path: "onnx/model_quantized.onnx",
        sha256: "5be69cf31b8eaf05a7d444fc748c860e82936ebac433ccef0a4c65a6d18ee6dc",
        bytes: 1_478_507_418,
    },
    ModelFile {
        path: "SHA256SUMS",
        sha256: "d9148eb45507e60794c3f5682e247739464a4c56a42a1a304f797f41d3f117c6",
        bytes: 777,
    },
    ModelFile {
        path: "LICENSE",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        bytes: 11_358,
    },
    ModelFile {
        path: "NOTICE",
        sha256: "840c1e8bb6b89431fd9d594599f45e58619a03e401530619643b5a70912e9b22",
        bytes: 1_556,
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct ModelStatus {
    pub model_id: String,
    pub repository: String,
    pub revision: String,
    pub license: String,
    pub runtime: String,
    pub runtime_version: String,
    pub parameters: u64,
    pub quantized_bytes: u64,
    pub model_dir: String,
    pub installed: bool,
    pub missing: Vec<String>,
    /// File presenti ma con una dimensione diversa da quella pubblicata.
    /// Il controllo è economico e intercetta copie parziali o di un altro
    /// modello senza leggere 1,5 GB a ogni avvio.
    pub invalid: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileCheck {
    pub path: String,
    pub expected_sha256: String,
    pub actual_sha256: Option<String>,
    pub ok: bool,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub files: Vec<FileCheck>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallReport {
    pub installed: bool,
    pub model_dir: String,
    pub bytes: u64,
    pub files: Vec<String>,
}

pub fn model_dir(paths: &AppPaths) -> PathBuf {
    paths.models_dir.join(MODEL_ID)
}

pub fn status(paths: &AppPaths) -> ModelStatus {
    let dir = model_dir(paths);
    let mut missing = Vec::new();
    let mut invalid = Vec::new();
    for file in FILES {
        match std::fs::metadata(dir.join(file.path)) {
            Ok(metadata) if metadata.len() == file.bytes => {}
            Ok(metadata) => invalid.push(format!(
                "{} ({} byte, attesi {})",
                file.path,
                metadata.len(),
                file.bytes
            )),
            Err(_) => missing.push(file.path.to_string()),
        }
    }
    ModelStatus {
        model_id: MODEL_ID.to_string(),
        repository: REPOSITORY.to_string(),
        revision: REVISION.to_string(),
        license: LICENSE.to_string(),
        runtime: RUNTIME.to_string(),
        runtime_version: RUNTIME_VERSION.to_string(),
        parameters: PARAMETERS,
        quantized_bytes: QUANTIZED_BYTES,
        model_dir: dir.display().to_string(),
        installed: missing.is_empty() && invalid.is_empty(),
        missing,
        invalid,
    }
}

pub fn verify(paths: &AppPaths) -> VerifyReport {
    let dir = model_dir(paths);
    let mut files = Vec::new();
    let mut ok = true;
    for file in FILES {
        let path = dir.join(file.path);
        let actual = sha256_file(&path).ok();
        let file_ok = actual.as_deref() == Some(file.sha256);
        ok &= file_ok;
        files.push(FileCheck {
            path: file.path.to_string(),
            expected_sha256: file.sha256.to_string(),
            actual_sha256: actual,
            ok: file_ok,
            bytes: file.bytes,
        });
    }
    VerifyReport { ok, files }
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Installa i file ufficiali nella cartella modelli dell'utente.
///
/// L'installazione è atomica: i file vengono scritti in una cartella
/// temporanea, verificati con SHA-256 e solo allora spostati nella posizione
/// definitiva. Richiede rete; dopo l'installazione il modello funziona offline.
pub fn install(paths: &AppPaths, force: bool) -> Result<InstallReport, String> {
    install_with_progress(paths, force, |_, _| {})
}

static INSTALL: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn install_with_progress(
    paths: &AppPaths,
    force: bool,
    progress: impl Fn(u64, u64),
) -> Result<InstallReport, String> {
    let _guard = INSTALL
        .try_lock()
        .map_err(|_| "Installazione Horizon già in corso.")?;
    let total = FILES.iter().map(|f| f.bytes).sum();
    progress(0, total);
    let target = model_dir(paths);
    if target.is_dir() && !force {
        let existing = verify(paths);
        if existing.ok {
            progress(total, total);
            return Ok(InstallReport {
                installed: true,
                model_dir: target.display().to_string(),
                bytes: FILES.iter().map(|file| file.bytes).sum(),
                files: FILES.iter().map(|file| file.path.to_string()).collect(),
            });
        }
    }
    std::fs::create_dir_all(&paths.models_dir)
        .map_err(|error| format!("cartella modelli: {error}"))?;
    let temp = paths
        .models_dir
        .join(format!(".{MODEL_ID}.{REVISION}.partial"));
    std::fs::create_dir_all(temp.join("onnx"))
        .map_err(|error| format!("cartella temporanea: {error}"))?;

    {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            .timeout(std::time::Duration::from_secs(7200))
            .user_agent("caa-writer/decision-model-installer")
            .build()
            .map_err(|error| format!("client HTTP: {error}"))?;
        let mut done = 0;
        for file in FILES {
            let url = format!(
                "https://huggingface.co/{REPOSITORY}/resolve/{REVISION}/{}",
                file.path
            );
            let destination = temp.join(file.path);
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("cartella {}: {error}", parent.display()))?;
            }
            download_verified(
                &client,
                &url,
                &destination,
                file.sha256,
                file.bytes,
                |bytes| progress(done + bytes, total),
            )?;
            done += file.bytes;
            progress(done, total);
        }
    }

    if target.exists() {
        std::fs::remove_dir_all(&target)
            .map_err(|error| format!("rimozione versione precedente: {error}"))?;
    }
    std::fs::rename(&temp, &target).map_err(|error| format!("installazione atomica: {error}"))?;

    // Un successore sostituisce il precedente nello stesso pacchetto: i pesi
    // del modello vecchio non restano sul disco dell'utente.
    for legacy in LEGACY_MODEL_IDS {
        let dir = paths.models_dir.join(legacy);
        if dir.is_dir() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    // Manifest copiato accanto ai pesi per diagnostica offline.
    let manifest = serde_json::json!({
        "model_id": MODEL_ID,
        "repository": REPOSITORY,
        "revision": REVISION,
        "runtime": RUNTIME,
        "runtime_version": RUNTIME_VERSION,
        "tokenizer_version": TOKENIZER_VERSION,
        "license": LICENSE,
        "parameters": PARAMETERS,
        "quantized_bytes": QUANTIZED_BYTES,
        "files": FILES.iter().map(|file| serde_json::json!({
            "path": file.path,
            "sha256": file.sha256,
            "bytes": file.bytes,
        })).collect::<Vec<_>>(),
    });
    std::fs::write(
        target.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("manifest: {error}"))?;

    Ok(InstallReport {
        installed: true,
        model_dir: target.display().to_string(),
        bytes: FILES.iter().map(|file| file.bytes).sum(),
        files: FILES.iter().map(|file| file.path.to_string()).collect(),
    })
}

fn download_verified(
    client: &reqwest::blocking::Client,
    url: &str,
    destination: &Path,
    expected_sha256: &str,
    expected_bytes: u64,
    progress: impl Fn(u64),
) -> Result<(), String> {
    let mut written = match std::fs::symlink_metadata(destination) {
        Ok(meta) if meta.is_file() => meta.len(),
        Ok(_) => return Err("Percorso temporaneo Horizon non valido.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e.to_string()),
    };
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    if written > 0 && written <= expected_bytes {
        let mut existing = File::open(destination).map_err(|e| e.to_string())?;
        loop {
            let n = existing.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }
        if written == expected_bytes
            && format!("{:x}", hasher.clone().finalize()) == expected_sha256
        {
            return Ok(());
        }
    }
    let mut request = client.get(url);
    if written > 0 && written < expected_bytes {
        request = request.header("Range", format!("bytes={written}-"));
    }
    let mut response = request
        .send()
        .map_err(|error| format!("{url}: {}", error.without_url()))?;
    match response.status().as_u16() {
        200 => {
            written = 0;
            hasher = Sha256::new();
        }
        206 if written > 0 && written < expected_bytes => {
            let expected = format!("bytes {written}-{}/{expected_bytes}", expected_bytes - 1);
            if response
                .headers()
                .get("content-range")
                .and_then(|h| h.to_str().ok())
                != Some(expected.as_str())
            {
                return Err("Horizon: intervallo di ripresa errato.".into());
            }
        }
        _ => return Err(format!("{url}: HTTP {}", response.status())),
    }
    progress(written);
    let mut file = File::options()
        .create(true)
        .write(true)
        .truncate(written == 0)
        .append(written > 0)
        .open(destination)
        .map_err(|error| format!("{}: {error}", destination.display()))?;
    let mut last = written;
    loop {
        let read = response
            .read(&mut buffer)
            .map_err(|error| format!("{url}: {error}"))?;
        if read == 0 {
            break;
        }
        if written + read as u64 > expected_bytes {
            return Err("Horizon: dimensione superiore al manifest.".into());
        }
        hasher.update(&buffer[..read]);
        file.write_all(&buffer[..read])
            .map_err(|error| format!("{}: {error}", destination.display()))?;
        written += read as u64;
        if written - last >= 512 * 1024 {
            progress(written);
            last = written;
        }
    }
    file.flush()
        .map_err(|error| format!("{}: {error}", destination.display()))?;
    if written != expected_bytes {
        return Err(format!(
            "{}: dimensione {written} diversa da {expected_bytes}",
            destination.display()
        ));
    }
    let actual = format!("{:x}", hasher.finalize());
    if actual != expected_sha256 {
        drop(file);
        let _ = std::fs::remove_file(destination);
        return Err(format!(
            "{}: SHA-256 {actual} diverso da {expected_sha256}",
            destination.display()
        ));
    }
    Ok(())
}

pub fn remove(paths: &AppPaths) -> Result<bool, String> {
    let _guard = INSTALL
        .try_lock()
        .map_err(|_| "Installazione Horizon in corso.")?;
    let partial = paths
        .models_dir
        .join(format!(".{MODEL_ID}.{REVISION}.partial"));
    if partial.is_dir() {
        std::fs::remove_dir_all(partial).map_err(|e| e.to_string())?;
    }
    let dir = model_dir(paths);
    if !dir.exists() {
        return Ok(false);
    }
    std::fs::remove_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_or_restart_horizon() {
        use std::net::TcpListener;
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("weights");
        let hash = format!("{:x}", Sha256::digest(b"abcdef"));
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .build()
            .unwrap();
        for (status, body, ok) in [
            (
                "206 Partial Content\r\nContent-Range: bytes 3-5/6",
                "def",
                true,
            ),
            ("200 OK", "abcdef", true),
            (
                "206 Partial Content\r\nContent-Range: bytes 2-5/6",
                "cdef",
                false,
            ),
            (
                "206 Partial Content\r\nContent-Range: bytes 3-5/6",
                "xyz",
                false,
            ),
        ] {
            std::fs::write(&path, b"abc").unwrap();
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/weights", server.local_addr().unwrap());
            let worker = std::thread::spawn(move || {
                use std::io::BufRead;
                let (mut socket, _) = server.accept().unwrap();
                let headers = std::io::BufReader::new(&socket)
                    .lines()
                    .map(Result::unwrap)
                    .take_while(|line| !line.is_empty())
                    .collect::<Vec<_>>();
                assert!(headers
                    .iter()
                    .any(|h| h.eq_ignore_ascii_case("range: bytes=3-")));
                write!(
                    socket,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            });
            let result = download_verified(&client, &url, &path, &hash, 6, |_| {});
            worker.join().unwrap();
            assert_eq!(result.is_ok(), ok);
            if ok {
                assert_eq!(std::fs::read(&path).unwrap(), b"abcdef");
                download_verified(&client, &url, &path, &hash, 6, |_| {}).unwrap();
            }
        }
    }

    #[test]
    fn manifest_is_internally_consistent() {
        assert_eq!(FILES.len(), 8);
        for file in FILES {
            assert_eq!(file.sha256.len(), 64, "{}", file.path);
            assert!(file.bytes > 0, "{}", file.path);
        }
        let total: u64 = FILES.iter().map(|file| file.bytes).sum();
        assert!(total > QUANTIZED_BYTES);
    }

    #[test]
    fn status_reports_missing_files_without_model() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::new(dir.path().to_path_buf(), dir.path().to_path_buf());
        let status = status(&paths);
        assert!(!status.installed);
        assert_eq!(status.missing.len(), FILES.len());
    }

    #[test]
    fn sha256_matches_known_value() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("probe.txt");
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn status_flags_wrong_sizes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::new(dir.path().to_path_buf(), dir.path().to_path_buf());
        let target = model_dir(&paths);
        for file in FILES {
            let path = target.join(file.path);
            std::fs::create_dir_all(path.parent().expect("cartella")).expect("mkdir");
            // File sparsi: la dimensione è quella attesa senza occupare disco.
            std::fs::File::create(&path)
                .and_then(|handle| handle.set_len(file.bytes))
                .expect("file di prova");
        }
        assert!(status(&paths).installed);
        let broken = target.join("tokenizer.json");
        std::fs::File::create(&broken)
            .and_then(|handle| handle.set_len(1))
            .expect("troncamento");
        let reported = status(&paths);
        assert!(!reported.installed);
        assert!(reported.missing.is_empty());
        assert_eq!(reported.invalid.len(), 1);
        assert!(reported.invalid[0].starts_with("tokenizer.json"));
    }

    #[test]
    fn embedded_manifest_matches_constants() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("radice repository")
            .join("resources/decision/horizon-multilingual-zeroshot-large.manifest.json");
        let text = std::fs::read_to_string(&path).expect("manifest versionato");
        let manifest: serde_json::Value = serde_json::from_str(&text).expect("JSON valido");
        assert_eq!(manifest["model_id"], MODEL_ID);
        assert_eq!(manifest["repository"], REPOSITORY);
        assert_eq!(manifest["revision"], REVISION);
        assert_eq!(manifest["license"], LICENSE);
        assert_eq!(manifest["runtime_version"], RUNTIME_VERSION);
        let files = manifest["files"].as_array().expect("files");
        assert_eq!(files.len(), FILES.len());
        for expected in FILES {
            let found = files
                .iter()
                .find(|file| file["path"] == expected.path)
                .unwrap_or_else(|| panic!("file mancante nel manifest: {}", expected.path));
            assert_eq!(found["sha256"], expected.sha256, "{}", expected.path);
            assert_eq!(
                found["bytes"].as_u64(),
                Some(expected.bytes),
                "{}",
                expected.path
            );
        }
    }
}
