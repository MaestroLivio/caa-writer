"""Lotto grafico reversibile sui dieci piloti. Solo su copie temporanee."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[2]


def fingerprint(root):
    return {f.relative_to(root): sha256(f.read_bytes()).digest()
            for f in root.rglob("*") if f.is_file() and f.name != ".editor-generation"}


def document(path):
    with zipfile.ZipFile(path) as archive:
        data = json.loads(archive.read("document.json"))["universal"]
        files = {key: archive.read(key) for key in archive.namelist()
                 if key.startswith("assets/") or key in ("licenses.json", "preferences.json")}
        return data, files


def first_difference(a, b, path=""):
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return next((first_difference(x,y,f"{path}/{i}") for i,(x,y) in enumerate(zip(a,b)) if x!=y),path)
    if isinstance(a,dict) and isinstance(b,dict) and a.keys()==b.keys():
        return next((first_difference(a[k],b[k],f"{path}/{k}") for k in a if a[k]!=b[k]),path)
    return path, str(a)[:60], str(b)[:60]


def check(tmp, binary):
    resources = tmp / "resources"
    for folder in ["dictionaries", "symbol-packs/core", "library"]:
        shutil.copytree(ROOT / "resources" / folder, resources / folder,
                        ignore=shutil.ignore_patterns("._*"))
    lib = resources / "library"

    def call(method, params, access="read"):
        result = subprocess.run([binary, "--dev-library", "--no-bridge", "--access", access,
                                 "--resources", resources, "--data-dir", tmp / "data",
                                 "call", "dev.library." + method, json.dumps(params)],
                                text=True, capture_output=True, timeout=180)
        assert not result.returncode, result.stderr
        return json.loads(result.stdout)

    entries = {e["id"]: e for e in json.loads((lib / "manifest.json").read_text())["entries"]}
    before = fingerprint(lib)
    edits = []
    expected = {}
    with (ROOT / "docs/attribuzioni_piloti.csv").open() as stream:
        for row in csv.DictReader(stream):
            path = entries[row["materiale"]]["path"]
            data, files = document(resources / path)
            page, el = next((p, e) for p in data["pages"] for e in p["elements"]
                            if not e.get("locked") and e.get("visible", True))
            style = {"border_color": "#227799"}
            assert el["style"].get("border_color") != style["border_color"]
            edits.append(dict(op="edit", path=path, commands=[
                dict(op="set_style", page=page["id"], id=el["id"], style=style)]))
            el["style"].update(style)
            expected[path] = (data, files)
    assert len(edits) == 10
    change = dict(op="batch", edits=edits)
    draft = call("propose", dict(change=change))
    assert len(draft["items"]) == 10 and fingerprint(lib) == before
    for item in draft["items"]:
        assert len(item["page_svgs"]) == item["pages"] and all("<svg" in s for s in item["page_svgs"])
    result = call("commit", dict(change=change, revision=draft["revision"], confirm=True), "admin")
    assert result["saved"] and len(result["entries"]) == 10
    revision = call("history", {})["revision"]
    assert revision == result["generation"]
    discrepancies = []
    for path, (wanted, assets) in expected.items():
        doc, embedded = document(resources / path)
        if assets != embedded:
            print(path, "asset", sorted(assets.keys() ^ embedded.keys())[:5],
                  [k for k in assets.keys() & embedded.keys() if assets[k] != embedded[k]][:5], flush=True)
            discrepancies.append(path)
        for model in (doc, wanted):
            model.pop("updated_at", None)
        if wanted != doc:
            print(path, first_difference(wanted, doc), flush=True)
            discrepancies.append(path)
    assert call("rollback", dict(revision=revision, target=revision, confirm=True), "admin")["saved"]
    assert before == fingerprint(lib)
    assert not discrepancies, discrepancies
    print("OK 10 piloti, anteprime, modifica di solo stile, asset e ripristino integrale")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(tmp), Path(sys.argv[1]).resolve())
