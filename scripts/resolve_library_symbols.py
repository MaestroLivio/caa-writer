"""L13 – edizione locale 0.20.0. Richiede la CLI debug e il catalogo locale.

python3 scripts/resolve_library_symbols.py /percorso/symbol-packs/arasaac
Non modifica gli originali, il catalogo ARASAAC o il profilo dell'app.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import shutil
import tempfile
import zipfile

from check_library_baseline import BASE_SHA256, inspect
from pilot_review import Editor, RES, ROOT, load, write

CATALOG_HASH = "c7c39413f30334d7119ac4c14f1d6ddc2c0c809ac193daf3f7daf756a3ef9377"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def catalog(base, rows, expected=CATALOG_HASH):
    data = json.loads((base / "manifest.json").read_text())
    pack = data["pack"]
    require(pack["id"] == "arasaac" and pack["author"] == "Sergio Palao"
            and pack["license"] == "CC BY-NC-SA 4.0", "Verificare il catalogo e i crediti")
    keys = sorted({int(k) for row in rows for k in row["arasaac"].split("+")})
    symbols = {s["id"]: s for s in data["symbols"]}
    files = {}
    for key in keys:
        item = symbols[f"arasaac.picto.{key}"]
        path = base / f"svg/picto_{key}.svg"
        require(item["source"] == f"https://arasaac.org/pictograms/{key}"
                and item["arasaac_id"] == key and base / item["file"] == path, key)
        files[str(key)] = (item, path.read_bytes())
    signature = "".join(hashlib.sha256(raw).hexdigest() for _, raw in files.values())
    require(hashlib.sha256(signature.encode()).hexdigest() == expected,
            "Pittogrammi diversi da quelli esaminati. Ripetere la verifica visiva.")
    return pack, files


def picture(row, pack, files):
    parts = [files[key] for key in row["arasaac"].split("+")]
    require(" + ".join(s["label"] for s, _ in parts) == row["etichette"], row)
    if len(parts) == 1:
        symbol = parts[0][0]["id"]
        svg = parts[0][1].decode()
    else:
        require(len(parts) == 2, row)
        symbol = "caa.pair." + row["arasaac"].replace("+", ".")
        # Affiancamento senza ritaglio o alterazione dei PNG originali.
        svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1020 500">'
        for i, (_, raw) in enumerate(parts):
            svg += raw.decode().strip().replace("<svg ", f'<svg x="{520*i}" ', 1)
        svg += "</svg>"
    credits = [dict(symbol_id=symbol, label=s["label"], source_url=s["source"],
                    author=pack["author"] + " · " + pack["rights_holder"],
                    license=pack["license"], license_url=pack["license_url"]) for s, _ in parts]
    return dict(symbol_id=symbol, svg=svg), credits


def plan(resources, report, rows, pack, files):
    index = {x["id"]: x for x in json.loads((resources / "library/manifest.json").read_text())["entries"]}
    missing = {(x["document_id"], x["page_id"], x["element_id"]): x["cell_id"]
               for x in report["issues"] if x["code"] == "pittogramma-assente"}
    require(report["by_code"] == {"pittogramma-assente": 802, "simbolo-non-risolto": 798}
            and len(rows) == len(missing) == 802, "Base di revisione inattesa")
    edits, expected, register = [], {}, []
    for name in sorted({r["documento"] for r in rows}):
        path = index[name]["path"]
        doc = load(resources / path)
        expected[path] = doc
        elements = {(p["id"], e["id"]): e for p in doc["pages"] for e in p["elements"]}
        commands = []
        for row in (r for r in rows if r["documento"] == name):
            page, key = row["pagina"], row["elemento"]
            cell = missing.pop((name, page, key))
            el = elements[page, key]
            target = next(c for c in el["grid"]["cells"] if c["id"] == cell) if cell else el
            require(not el["locked"] and target["text"].lower() == row["testo"]
                    and not any(target.get(k) for k in ("symbol_id", "svg", "image_asset")), row)
            pic, credits = picture(row, pack, files)
            if cell:
                target.update(pic, missing_symbol=False)
                patch = dict(grid=el["grid"])
            else:
                require(el["kind"] == "symbol" and el["metadata"]["missing_symbol"], row)
                meta = el["metadata"].copy()
                meta.pop("missing_symbol")
                meta.pop("missing_label", None)
                patch = dict(pic, metadata=meta)
                el.update(patch)
            commands.append(dict(op="update_element", page=page, id=key, patch=patch))
            for credit in credits:
                if credit not in doc["licenses"]:
                    doc["licenses"].append(credit)
            register.append(dict(row, cella=cell, voce=target["spoken_text"], percorso=path,
                                 fonti=" ".join(c["source_url"] for c in credits)))
        commands.append(dict(op="update_document", patch=dict(licenses=doc["licenses"])))
        edits.append(dict(op="edit", path=path, commands=commands))
    require(not missing and len(edits) == 49, "Lotto incompleto")
    return dict(op="batch", edits=edits), expected, register


def verify(resources, expected):
    for path, ref in expected.items():
        doc = load(resources / path)
        require(dict(doc, updated_at=None) == dict(ref, updated_at=None), path)
        with zipfile.ZipFile(resources / path) as new, zipfile.ZipFile(RES / path) as old:
            for entry in old.namelist():
                if entry.startswith("assets/") or entry in ("licenses.json", "preferences.json"):
                    require(new.read(entry) == old.read(entry), (path, entry))
            original = load(RES / path)
            previous = {(p["id"], e["id"]): e for p in original["pages"] for e in p["elements"]}
            for page in doc["pages"]:
                for el in page["elements"]:
                    old_el = previous[page["id"], el["id"]]
                    targets = [(el, (old_el["metadata"] or {}).get("missing_symbol"))]
                    cells = (old_el["grid"] or {}).get("cells", [])
                    targets.extend((c, before["missing_symbol"]) for c, before in
                                   zip((el["grid"] or {}).get("cells", []), cells, strict=True))
                    for target, missing in targets:
                        if not missing:
                            continue
                        sid = target.get("symbol_id") or ""
                        require(sid and target["svg"], path)
                        require(new.read(f"assets/symbols/{sid}.svg") == target["svg"].encode(), sid)


def run(base, out, work):
    resources = work / "resources"
    for folder in ("library", "dictionaries", "symbol-packs/core"):
        shutil.copytree(RES / folder, resources / folder, ignore=shutil.ignore_patterns("._*", ".DS_Store"))
    snapshot = json.dumps(inspect(resources)[0], sort_keys=True, indent=2) + "\n"
    require(hashlib.sha256(snapshot.encode()).hexdigest() == BASE_SHA256, "Base 0.20.0 diversa")
    with (ROOT / "docs/pittogrammi_l13.csv").open(encoding="utf-8") as file:
        rows = list(csv.DictReader(file))
    pack, files = catalog(base, rows)
    editor = Editor(work / "data", resources, True)
    try:
        before = editor.call("library.validate", bundled=True)
        change, expected, register = plan(resources, before, rows, pack, files)
        print("Verifica anteprime", len(expected), flush=True)
        preview = editor.call("dev.library.propose", change=change)
        require(not preview["saved"] and len(preview["items"]) == len(expected), "Anteprima incompleta")
        for item in preview["items"]:
            require(not item["warnings"], (item["path"], item["warnings"]))
        print("Revisione locale", preview["revision"], flush=True)
        result = editor.call("dev.library.commit", revision=preview["revision"], change=change, confirm=True)
        require(result["generation"] == editor.call("dev.library.history")["revision"], "Generazione diversa")
        verify(resources, expected)
        after = editor.call("library.validate", bundled=True)
        require(after["documents"] == 350 and not after["errors"] and not after["warnings"], after["by_code"])
    finally:
        editor.close()
    out.mkdir(parents=True, exist_ok=False)
    # La generazione attiva rimanda al registro, necessario per le revisioni successive.
    shutil.copytree(resources, out / "resources", copy_function=shutil.copyfile)
    verify(out / "resources", expected)
    with (out / "Registro.csv").open("w", encoding="utf-8-sig", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=register[0])
        writer.writeheader()
        writer.writerows(register)
    write(out / "Verifica.json", dict(prima=before, dopo=after, catalogo=pack,
                                      revisione=preview["revision"], generazione=result["generation"]))
    print(after)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalogo", type=Path)
    args = parser.parse_args()
    output = ROOT / ".local/Pittogrammi-L13"
    require(not output.exists(), f"Destinazione esistente {output}")
    with tempfile.TemporaryDirectory() as tmp:
        run(args.catalogo.resolve(), output, Path(tmp))
