"""Confronta gli originali con i registri di partenza, senza modificarli.

--snapshot emette su stdout le impronte della revisione corrente.
--compare FILE confronta una revisione salvata, anche dopo cambiamenti autorizzati.
"""
import argparse
from collections import Counter, defaultdict
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
# Impronta della base di redazione 0.20.0. Non aggiornarla automaticamente.
BASE_SHA256 = "b37cf1fab57b1db268aad24ea88b1522572ae1fbdc4d9e0f04f95dbb67457678"
CODES = ("pittogramma-assente", "simbolo-non-risolto")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inspect(resources):
    library = (resources / "library").resolve(strict=True)
    raw = (library / "manifest.json").read_bytes()
    entries = json.loads(raw)["entries"]
    files, assets, materials = {}, {}, {}
    for entry in entries:
        key = entry["id"]
        if not key or key in files:
            raise ValueError(f"ID vuoto o duplicato: {key}")
        files[key] = {}
        for field in ("path", "preview"):
            path = (resources / entry[field]).resolve(strict=True)
            path.relative_to(library)
            files[key][field] = digest(path.read_bytes())
        with zipfile.ZipFile(resources / entry["path"]) as archive:
            names = archive.namelist()
            if len(names) != len(set(names)):
                raise ValueError(f"Voci duplicate in {key}")
            embedded = [name for name in names if name.startswith("assets/") and not name.endswith("/")]
            for name in embedded:
                assets[(key, name)] = digest(archive.read(name))
            files[key]["metadata"] = digest(json.dumps(entry, sort_keys=True).encode())
            files[key]["credits"] = digest(archive.read("licenses.json"))
            materials[key] = [entry["category_id"], key, entry["pages"], entry["elements"],
                              entry["missing_symbols"], len(embedded), len(json.loads(archive.read("licenses.json")))]
    snapshot = {"manifest": digest(raw), "files": files,
                "assets": {json.dumps(key): value for key, value in assets.items()}}
    return snapshot, materials, assets


def diff(before, after):
    changes = {}
    if before["manifest"] != after["manifest"]:
        changes["manifest"] = "modificato"
    for section in ("files", "assets"):
        a, b = before[section], after[section]
        for key in sorted(a.keys() | b.keys()):
            if a.get(key) != b.get(key):
                changes.setdefault(section, {})[key] = (
                    "aggiunto" if key not in a else "rimosso" if key not in b else
                    [k for k in b[key] if a[key].get(k) != b[key][k]] if section == "files" else "modificato"
                )
    return changes


def rows(name):
    with (ROOT / "docs" / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.reader(stream))[1:]


def verify(report, materials, assets):
    positions = defaultdict(Counter)
    for issue in report["issues"]:
        key = tuple(issue[k] or "" for k in ("package_id", "document_id", "page_id", "element_id", "cell_id"))
        positions[key][issue["code"]] += 1
    per_doc = Counter(key[1] for key in positions)
    observed = [list(key) + [str(count[c]) for c in CODES] for key, count in positions.items()]
    inventory = [[str(x) for x in [*item[:5], per_doc[key], *item[5:]]] for key, item in materials.items()]
    expected_assets = [(r[0], r[2], r[3]) for r in rows("INVENTARIO_ATTRIBUZIONI.csv")]
    for name, actual, expected in [
        ("posizioni", observed, rows("libreria_avvisi.csv")),
        ("documenti", inventory, rows("libreria_inventario.csv")),
        ("asset", [(key, path, sha) for (key, path), sha in assets.items()], expected_assets),
    ]:
        if sorted(actual) != sorted(expected):
            raise ValueError(f"Scarto nel registro {name}. Verificare le revisioni prima di procedere.")
    expected = dict(documents=350, valid=301, errors=0, warnings=1600, issues_total=1600,
                    affected_pages=253, affected_positions=802, by_code=dict(zip(CODES, (802, 798))))
    for field, value in expected.items():
        if report[field] != value:
            raise ValueError(f"{field}: {report[field]} invece di {value}")
    if len(set(assets.values())) != 757:
        raise ValueError("Numero di asset distinti diverso dalla base")
    return expected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--resources", type=Path, default=ROOT / "resources")
    parser.add_argument("--binary", type=Path, default=ROOT / "src-tauri/target/debug/caa-cli")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--snapshot", action="store_true")
    mode.add_argument("--compare", type=Path)
    args = parser.parse_args()
    state, materials, assets = inspect(args.resources)
    serialized = json.dumps(state, sort_keys=True, indent=2) + "\n"
    if args.snapshot:
        sys.stdout.write(serialized)
        return 0
    if args.compare:
        delta = diff(json.loads(args.compare.read_text()), state)
        print(json.dumps(delta, ensure_ascii=False, indent=2))
        return int(bool(delta))
    if digest(serialized.encode()) != BASE_SHA256:
        raise ValueError("Impronte diverse dalla base 0.20.0. Confrontare con --compare prima di approvare il lotto.")
    with tempfile.TemporaryDirectory() as data:
        raw = subprocess.check_output([args.binary, "--no-bridge", "--access", "read",
                                       "--data-dir", data, "--resources", args.resources.resolve(),
                                       "call", "library.validate", '{"bundled":true}'])
    counts = verify(json.loads(raw), materials, assets)
    if state != inspect(args.resources)[0]:
        raise ValueError("Risorse cambiate durante la verifica. Ripetere su una copia stabile.")
    print(json.dumps(dict(counts, assets=len(assets), distinct_assets=len(set(assets.values())))))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        sys.exit(f"Verifica interrotta: {error}")
