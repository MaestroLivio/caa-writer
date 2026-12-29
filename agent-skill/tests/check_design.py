"""Contratto CLI/MCP della modifica grafica. Opera solo su una copia temporanea."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile


def snapshot(path):
    with zipfile.ZipFile(path) as archive:
        return {key: archive.read(key) for key in archive.namelist()}


def check(directory, binary):
    resources = directory / "resources"
    source = Path(__file__).resolve().parents[2] / "resources"
    path = "library/boards/boards.agenda-tempo.caadoc"
    for folder in ("dictionaries", "symbol-packs/core"):
        shutil.copytree(source / folder, resources / folder)
    (resources / "library/boards").mkdir(parents=True)
    (resources / "library/previews").mkdir()
    for name in ("library/manifest.json", path):
        shutil.copyfile(source / name, resources / name)
    args = ["--dev-library", "--resources", str(resources), "--data-dir", str(directory / "data")]
    spec = dict(path=path, page="home", ids=["c1", "c2"], style={"background": "#ffdd88"})
    original = snapshot(resources / path)

    def cli(method, params, mode="read", success=True):
        result = subprocess.run([binary / "caa-cli", *args, "--access", mode, "call",
                                 "dev.library." + ("design_" if method in ("preview", "apply") else "") + method, json.dumps(params)],
                                capture_output=True, text=True, timeout=120)
        assert (result.returncode == 0) == success, result.stderr or result.stdout[:200]
        if success:
            return json.loads(result.stdout)

    # I sottocomandi diretti non devono aggirare la protezione degli originali.
    target = resources / path
    for cmd in (["page", "add", target, "--title", "Test"],
                ["document", "export", target, "--format", "html", "--out", target]):
        blocked = subprocess.run([binary / "caa-cli", *args, "--access", "admin", *cmd],
                                 capture_output=True, text=True, timeout=120)
        assert blocked.returncode != 0 and "Libreria protetta" in blocked.stderr, blocked.stderr
    private = directory / "copia.caadoc"
    operation = [binary / "caa-cli", *args, "page", "add", target, "--out", private]
    subprocess.run([*operation, "--dry-run"], capture_output=True, check=True, timeout=30)
    assert not private.exists()
    subprocess.run(operation, capture_output=True, check=True, timeout=30)
    assert private.is_file() and snapshot(target) == original

    draft = cli("preview", spec)
    assert len(draft["changes"]) == 2 and "<svg" in draft["svg"] and not draft["saved"]
    approved = dict(spec, revision=draft["revision"], confirm=True)
    cli("apply", approved, success=False)
    cli("apply", approved, "write", False)
    cli("apply", dict(approved, confirm=False), "admin", False)
    cli("apply", dict(approved, ids=["c2"]), "admin", False)
    cli("preview", dict(spec, ids=["c1", "c1"]), success=False)
    cli("preview", dict(spec, ids=["c1", "missing"]), success=False)
    assert snapshot(resources / path) == original

    calls = [{"jsonrpc": "2.0", "id": i, "method": "tools/call",
              "params": {"name": "dev_library_design_" + action, "arguments": params}}
             for i, (action, params) in enumerate([("preview", spec), ("apply", approved)], 1)]
    response = subprocess.run([binary / "caa-mcp", *args, "--access", "admin"],
                              input="".join(json.dumps(c) + "\n" for c in calls),
                              capture_output=True, text=True, timeout=30, check=True)
    results = [json.loads(line)["result"] for line in response.stdout.splitlines()]
    assert len(results) == 2 and all(not r.get("isError") for r in results), str(results)[-250:]
    assert json.loads(results[0]["content"][0]["text"])["revision"] == draft["revision"]
    assert json.loads(results[1]["content"][0]["text"])["saved"]
    cli("apply", approved, "admin", False)
    assert not cli("preview", spec)["changes"]
    after = snapshot(resources / path)
    assert after.keys() == original.keys()
    expected = json.loads(original["document.json"])
    actual = json.loads(after["document.json"])
    for doc in (expected, actual):
        doc.pop("saved_at", None)
        doc["universal"].pop("updated_at", None)
    home = next(page for page in expected["universal"]["pages"] if page["id"] == "home")
    for element in home["elements"]:
        if element["id"] in spec["ids"]:
            element["style"].update(spec["style"])
    assert expected == actual, "Modifiche ulteriori rispetto allo stile approvato"
    for name in original.keys() - {"manifest.json", "document.json"}:
        assert original[name] == after[name], name
    assert (resources / "library/previews/boards.agenda-tempo.svg").is_file()
    assert (resources / "library/manifest.json").read_bytes() == (source / "library/manifest.json").read_bytes()
    edit = dict(change=dict(op="edit", path=path, commands=[
        dict(op="add_page", id="lab", title="Componenti", layout="absolute"),
        dict(op="insert_component", page="lab", id="fruit", preset="pair",
             text="Mela", second="Pera", x_mm=25, y_mm=30),
        dict(op="update_grid_cell", page="lab", id="fruit", cell_id="fruit-c2", spoken_text="La pera"),
        dict(op="apply_component", page="home", id="c2", preset="step"),
        dict(op="set_reading_order", page="home", id="c2", order=1),
        dict(op="set_cut_zone", page="home", id="c2", enabled=True),
        dict(op="set_guide_step", page="home", id="c2", step="Scegli una carta"),
        dict(op="set_style", page="home", id="c1", style={"background": "#123456"})]))
    staged = cli("propose", edit)
    assert staged["page_svgs"] and not staged["saved"]
    commit = dict(edit, revision=staged["revision"], confirm=True)
    cli("commit", commit, "write", False)
    cli("commit", dict(commit, revision="stale"), "admin", False)
    assert snapshot(target) == after
    rpc = [{"jsonrpc":"2.0", "id":i, "method":"tools/call",
            "params":{"name":"dev_library_" + name,"arguments":args_}}
           for i, (name,args_) in enumerate([("propose",edit), ("commit",commit), ("retired",{})],1)]
    response = subprocess.run([binary / "caa-mcp", *args, "--access", "admin"],
        input="".join(json.dumps(c) + "\n" for c in rpc), capture_output=True,
        text=True, timeout=30, check=True)
    answers = [json.loads(line)["result"] for line in response.stdout.splitlines()]
    assert len(answers) == 3 and all(not r.get("isError") for r in answers), str(answers)[-300:]
    proposed, applied, retired = [json.loads(r["content"][0]["text"]) for r in answers]
    assert proposed["revision"] == staged["revision"] and applied["saved"] and retired == []
    cli("commit", commit, "admin", False)
    assert b"#123456" in snapshot(target)["document.json"]
    saved = json.loads(snapshot(target)["document.json"])["universal"]
    card = next(e for p in saved["pages"] if p["id"] == "home" for e in p["elements"] if e["id"] == "c2")
    pair = next(p for p in saved["pages"] if p["id"] == "lab")["elements"][0]
    assert pair["grid"]["cells"][1]["spoken_text"] == "La pera"
    assert any('data-cut-zone="c2"' in svg for svg in staged["page_svgs"])
    assert card["style"]["background"] == "#E1F7EE"
    assert card["metadata"]["component"] == {"id": "step", "revision": 1}
    assert card["metadata"]["guide_step"] == "Scegli una carta"
    assert card["metadata"]["reading_order"] == 1 and card["metadata"]["cut_zone"]
    for method in ("save", "replace", "add", "delete"):
        cli(method, {}, "admin", False)
    def publish(**change):
        proposal = cli("propose", dict(change=change))
        approved = dict(change=change, revision=proposal["revision"], confirm=True)
        return cli("commit", approved, "admin")["entry"]

    # Due autori su due materiali. Ogni chiamata riapre il processo.
    added = publish(op="add", source=str(target), folder="boards",
                    category_id="aac", subcategory_id="generale")
    other = resources / added["path"]
    catalogue = resources / "library/manifest.json"
    files = [target, other, catalogue, resources / added["preview"],
             resources / "library/previews/boards.agenda-tempo.svg"]
    before = [f.read_bytes() for f in files]
    edits = [dict(op="edit", path=p, commands=[
        dict(op="set_style", page="home", id="c1", style={"background":"#DD4433"})])
             for p in (path, added["path"])]
    batch = dict(change=dict(op="batch",edits=edits))
    preview = cli("propose", batch)
    assert len(preview["items"]) == 2 and not preview["saved"]
    cli("propose", dict(change=dict(op="batch", edits=edits*2)), success=False)
    assert before == [f.read_bytes() for f in files]
    request = dict(batch, revision=preview["revision"], confirm=True)
    command = [binary / "caa-cli", *args, "--access", "admin", "call",
               "dev.library.commit", json.dumps(request)]
    authors = [subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(2)]
    results = [author.communicate(timeout=90) for author in authors]
    assert sum(author.returncode == 0 for author in authors) == 1, results
    assert any("occupata" in e.decode() or "cambiato" in e.decode() for _, e in results), results
    assert all(b"#DD4433" in snapshot(file)["document.json"] for file in files[:2])
    current = cli("history", {})
    assert current["entries"][0]["operation"] == "batch"
    assert current["entries"][0]["paths"] == [path, added["path"]]
    undo = dict(revision=current["revision"], target=current["revision"], confirm=True)
    cli("rollback", undo, "write", False)
    cli("rollback", dict(undo, confirm=False), "admin", False)
    cli("rollback", dict(undo, target="../"), "admin", False)
    changed = [f.read_bytes() for f in files]
    assert cli("rollback", undo, "admin")["saved"]
    assert before == [f.read_bytes() for f in files]
    cli("rollback", undo, "admin", False)
    cli("commit", request, "admin", False)
    latest = cli("history", {})["revision"]
    assert cli("rollback", dict(revision=latest, target=latest, confirm=True), "admin")["saved"]
    assert changed == [f.read_bytes() for f in files]
    print("OK lotto, concorrenza, ripristino e ripetizione dopo riavvio", flush=True)

    # La verifica dei riferimenti al ritiro richiede tutti i documenti attivi.
    manifest = json.loads((resources / "library/manifest.json").read_text())
    for item in manifest["entries"]:
        dest = resources / item["path"]
        if not dest.exists():
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source / item["path"], dest)

    copy = publish(op="add", source=str(target), folder="boards",
                   category_id="aac", subcategory_id="generale")
    assert copy["path"] != path
    new_file = resources / copy["path"]
    replaced = publish(op="replace", path=copy["path"], source=str(source / path))
    assert replaced["id"] == copy["id"]
    saved = new_file.read_bytes()
    publish(op="retire", path=copy["path"])
    assert cli("retired", {})[0]["id"] == copy["id"]
    assert new_file.read_bytes() == saved
    restored = publish(op="restore", path=copy["path"])
    assert restored == replaced and not cli("retired", {})
    assert new_file.read_bytes() == saved
    print("OK CLI + MCP, revisione, accessi, anteprima, asset, crediti e preferenze")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp), Path(sys.argv[1]).resolve())
