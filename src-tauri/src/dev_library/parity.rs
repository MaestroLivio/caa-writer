//! Esercita i comandi usati dalla GUI e confronta i binari reali sulle copie.
use super::tests::{copy_dir, TEST_LOCK};
use super::*;
use crate::{commands, paths::AppPaths};
use serde_json::json;
use std::fs;

#[test]
#[ignore = "richiede caa-cli, caa-mcp e python3"]
fn design_three_clients() {
    let _guard = TEST_LOCK.lock().unwrap();
    set_enabled(true);
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let res = root.join("gui/resources");
    let path = "library/boards/boards.agenda-tempo.caadoc";
    for folder in ["dictionaries", "symbol-packs/core"] {
        copy_dir(&repo.join("resources").join(folder), &res.join(folder)).unwrap();
    }
    fs::create_dir_all(res.join("library/boards")).unwrap();
    fs::create_dir_all(res.join("library/previews")).unwrap();
    for file in ["library/manifest.json", path] {
        fs::copy(repo.join("resources").join(file), res.join(file)).unwrap();
    }
    let engine = Engine::new(AppPaths::new(root.join("gui/data"), res.clone())).unwrap();
    let doc = open_document(&engine, path).unwrap().document;
    let locked = commands::document_apply(
        json!(doc),
        json!([{"op":"update_element","page":"home","id":"c3","patch":{"locked":true}}]),
    )
    .unwrap();
    save_document(&res, &locked.document, path).unwrap();
    for client in ["cli", "mcp"] {
        copy_dir(&res, &root.join(client).join("resources")).unwrap();
    }
    let doc = open_document(&engine, path).unwrap().document;
    let revision = document_revision(&res, path).unwrap();
    let preview = |id: &str| {
        commands::document_design_preview(
            doc.clone(),
            "home".into(),
            vec!["c1".into(), id.into()],
            json!({"background":"#ffdd88"}),
        )
    };
    let draft = preview("c2").unwrap();
    let errors = [preview("missing").unwrap_err(), preview("c3").unwrap_err()];
    fs::write(
        root.join("draft.json"),
        json!({"draft":draft,"errors":errors}).to_string(),
    )
    .unwrap();
    let edited = commands::document_apply(json!(doc), draft["commands"].clone()).unwrap();
    let bytes = fs::read(res.join(path)).unwrap();
    save_reviewed(&engine, &edited.document, path, &revision).unwrap();
    let stale = save_reviewed(&engine, &edited.document, path, &revision).unwrap_err();
    assert_eq!(stale, crate::dev_design::STALE);
    // Cargo può collocare il test in deps/ o in build/<crate>/<hash>/...
    let test_exe = std::env::current_exe().unwrap();
    let binaries = test_exe
        .ancestors()
        .find(|dir| {
            ["caa-cli", "caa-mcp"].iter().all(|name| {
                dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
                    .is_file()
            })
        })
        .expect("Compilare caa-cli e caa-mcp nello stesso profilo del test");
    let status = std::process::Command::new("python3")
        .arg(repo.join("agent-skill/tests/check_parity.py"))
        .arg(root)
        .arg(binaries)
        .status()
        .unwrap();
    assert!(status.success());
    let latest = generation::history(&engine).unwrap();
    assert_eq!(latest["entries"].as_array().unwrap().len(), 1);
    generation::rollback(
        &engine,
        &json!({"revision":latest["revision"],"target":latest["revision"],"confirm":true}),
    )
    .unwrap();
    assert_eq!(bytes, fs::read(res.join(path)).unwrap());
}
