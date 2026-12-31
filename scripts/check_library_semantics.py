"""Verifica offline l'edizione L14 e il suo registro, senza cambiare i materiali."""
import base64
from collections import Counter
import csv
import json
from pathlib import Path
import re
import tempfile
import zipfile

from pilot_review import Editor, ROOT, digest, load


def read(path):
    with path.open(encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def check(ok, message):
    if not ok:
        raise ValueError(message)


def key(row):
    return row["documento"], row["pagina"], row["elemento"]


def main():
    out = ROOT / ".local/Pittogrammi-L14"
    res = out / "resources"
    initial = ROOT / ".local/Pittogrammi-L13/resources"
    rows = read(out / "Registro.csv")
    review = read(out / "Semantica.csv")
    check(len(rows) == 802 and len(review) == len(set(map(key, review))) == 90, "Posizioni inattese")
    check(review == read(ROOT / "docs/semantica_l14.csv"), "Registro diverso dalla revisione")
    report = json.loads((out / "Verifica.json").read_text())
    with tempfile.TemporaryDirectory() as work:
        editor = Editor(Path(work), res, True)
        try:
            history = editor.call("dev.library.history")
            check(history["revision"] == report["generazione"], "Revisione diversa")
            print("Generazioni disponibili", len(history["entries"]), flush=True)
            quality = editor.call("library.validate", bundled=True)
            check(quality["valid"] == quality["documents"] == 350 and not quality["issues_total"],
                  quality["by_code"])
            print("CLI", quality["valid"], "validi", quality["warnings"], "avvisi", flush=True)
        finally:
            editor.close()
    paths = {e["path"] for e in json.loads((res / "library/manifest.json").read_text())["entries"]}
    changed = {p for p in paths if digest(res / p) != digest(initial / p)}
    before = {key(r): r for r in read(initial.parent / "Registro.csv") if "+" in r["arasaac"]}
    after = {key(r): r for r in rows}
    check(set(before) == set(map(key, review)), "Coppie non coperte")
    updates = [r for r in review if r["prima"] != r["dopo"]]
    check(len(updates) == 30 and len(changed) == 19 and
          changed == {after[key(r)]["percorso"] for r in updates}, "Differenze inattese")
    book = (out / "Revisione.html").read_text()
    check(book.count("<article ") == 90, "Schede mancanti")
    images = {base64.b64decode(b).decode() for b in re.findall('base64,([^"]+)', book)}
    for path in {after[key(r)]["percorso"] for r in review}:
        doc = load(res / path)
        elements = {(p["id"], e["id"]): e for p in doc["pages"] for e in p["elements"]}
        with zipfile.ZipFile(res / path) as archive:
            for r in review:
                pos = key(r)
                row = after[pos]
                if row["percorso"] != path:
                    continue
                el = elements[pos[1:]]
                check(el["svg"] in images and el["spoken_text"] == r["frase"], pos)
                check(r["prima"] == before[pos]["arasaac"] and r["dopo"] == row["arasaac"], pos)
                ids = r["dopo"].split("+")
                sid = ("caa.pair." if len(ids) == 2 else "arasaac.picto.") + ".".join(ids)
                check(el["symbol_id"] == sid and archive.read(f"assets/symbols/{sid}.svg") == el["svg"].encode(), pos)
                for ident in ids:
                    check(any(c["source_url"] == "https://arasaac.org/pictograms/" + ident
                              and c["symbol_id"] == sid and c["license"] == "CC BY-NC-SA 4.0"
                              and "Sergio Palao" in c["author"] for c in doc["licenses"]), pos)
    print("90 posizioni verificate, 19 materiali modificati e 331 invariati", Counter(r["esito"] for r in review))


if __name__ == "__main__":
    main()
