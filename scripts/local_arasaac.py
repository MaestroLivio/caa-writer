"""Prepara un pacchetto di sviluppo offline da un profilo CAA Writer locale."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import re
import sqlite3
import tempfile

import fetch_arasaac as ar


def install(profile, destination):
    destination = destination.resolve()
    if destination.is_relative_to(ar.ROOT.resolve()):
        raise ValueError("Scegli una destinazione esterna al progetto")
    if destination.exists():
        raise FileExistsError(destination)
    db = sqlite3.connect((profile.resolve() / "caa-writer.sqlite3").as_uri() + "?mode=ro", uri=True)
    keywords = defaultdict(list)
    for symbol, term in db.execute("SELECT symbol_id,term FROM symbol_keywords WHERE symbol_id LIKE 'arasaac.picto.%' ORDER BY symbol_id,term"):
        keywords[symbol].append({"keyword": term})
    catalog, aliases = [], {}
    for symbol, label, file in db.execute("SELECT id,label,data_path FROM symbols WHERE pack_id='arasaac' AND hide=0 ORDER BY id"):
        match = re.fullmatch(r"arasaac\.picto\.(\d+)", symbol)
        if match:
            catalog.append({"_id": int(match[1]), "keywords": [{"keyword": label}, *keywords[symbol]]})
        elif file and (match := re.fullmatch(r"picto_(\d+)\.svg", Path(file).name)):
            aliases[symbol] = int(match[1])
    db.close()
    if not catalog:
        raise ValueError("Nessun pittogramma locale")
    ids = {item["_id"] for item in catalog}
    mappings = []
    for c in json.loads(ar.LEXICON.read_text(encoding="utf-8"))["concepts"]:
        match = re.fullmatch(r"arasaac\.picto\.(\d+)", c.get("symbol_ref") or "")
        number = int(match[1]) if match else aliases.get("arasaac." + c["id"])
        if number in ids:
            mappings.append(dict(concept=c["id"], label=c["label"], meaning=c.get("meaning") or c["label"], arasaac_id=number))
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        pack = Path(tmp) / "arasaac"
        ar.SVG_DIR = pack / "svg"
        ar.SVG_DIR.mkdir(parents=True)
        for number in sorted(ids):
            name = f"picto_{number}"
            png = (profile / "assets/arasaac" / (name + ".png")).read_bytes()
            if not png.startswith(b"\x89PNG\r\n\x1a\n") or not png.endswith(bytes.fromhex("49454e44ae426082")):
                raise ValueError(name)
            (ar.SVG_DIR / (name + ".svg")).write_text(ar.png_to_svg(png), encoding="utf-8")
        manifest = ar.build_manifest(catalog, mappings)
        manifest["pack"]["description"] = f"Copia locale ARASAAC, {len(ids)} PNG e {len(mappings)} associazioni del lessico"
        (pack / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")
        pack.rename(destination)
        print(manifest["pack"]["description"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    install(args.profile, args.destination)
