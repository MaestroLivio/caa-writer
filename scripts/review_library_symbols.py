"""Riproduce L14 in una nuova copia locale della biblioteca L13. Solo CLI debug."""
import argparse
import base64
from collections import defaultdict
import csv
from html import escape
import json
from pathlib import Path
import shutil
import tempfile

from check_library_semantics import key, read
from pilot_review import Editor, ROOT, load, write
from resolve_library_symbols import catalog, picture, require

REVIEW_HASH = "172533d882dcaf272ce18a34b4d0f34a836a1f1f4fb9193b3b4b0b725fb18fb3"


def apply_review(resources, catalog_dir, rows, reviews, work):
    pack, files = catalog(catalog_dir, [{"arasaac": r["dopo"]} for r in reviews], REVIEW_HASH)
    paths = {e["id"]: e["path"] for e in json.loads((resources / "library/manifest.json").read_text())["entries"]}
    pairs = {key(r): r for r in rows if "+" in r["arasaac"]}
    require(len(pairs) == len(reviews) == 90, "Servono le 90 coppie L13")
    commands = defaultdict(list)
    documents = {}
    cards = []
    for review in reviews:
        pos = key(review)
        row = pairs.pop(pos)
        path = paths[pos[0]]
        require(row["percorso"] == path and row["arasaac"] == review["prima"], pos)
        if path not in documents:
            documents[path] = load(resources / path)
        doc = documents[path]
        el = next(e for p in doc["pages"] if p["id"] == pos[1] for e in p["elements"] if e["id"] == pos[2])
        require(el["symbol_id"] == "caa.pair." + row["arasaac"].replace("+", ".")
                and el["spoken_text"] == review["frase"] and el["text"].lower() == row["testo"], pos)
        if review["prima"] != review["dopo"]:
            require(not el["locked"], pos)
            row["arasaac"] = review["dopo"]
            row["etichette"] = " + ".join(files[k][0]["label"] for k in row["arasaac"].split("+"))
            pic, credits = picture(row, pack, files)
            row["fonti"] = " ".join(c["source_url"] for c in credits)
            for credit in credits:
                if credit not in doc["licenses"]:
                    doc["licenses"].append(credit)
            el.update(pic)
            commands[path].append(dict(op="update_element", page=pos[1], id=pos[2], patch=pic))
        svg = base64.b64encode(el["svg"].encode()).decode()
        cards.append(f'<article data-level="{escape(review["esito"])}"><h2>{escape(el["text"])}</h2>'
                     f'<img src="data:image/svg+xml;base64,{svg}" alt="{escape(row["etichette"])}">'
                     f'<p>{escape(el["spoken_text"])}</p><strong>{escape(review["esito"])}</strong>'
                     f'<p>{escape(review["nota"])}</p><a href="resources/{escape(path)}">{escape(doc["title"])}</a></article>')
    require(not pairs and len(commands) == 19 and sum(map(len, commands.values())) == 30, "Lotto diverso da L14")
    edits = []
    for path, steps in commands.items():
        steps.append(dict(op="update_document", patch=dict(licenses=documents[path]["licenses"])))
        edits.append(dict(op="edit", path=path, commands=steps))
    change = dict(op="batch", edits=edits)
    editor = Editor(work, resources, True)
    try:
        preview = editor.call("dev.library.propose", change=change)
        require(not preview["saved"] and len(preview["items"]) == 19 and
                not any(i["warnings"] for i in preview["items"]), "Verificare le anteprime")
        result = editor.call("dev.library.commit", revision=preview["revision"], change=change, confirm=True)
        for path, doc in documents.items():
            require(dict(load(resources / path), updated_at=None) == dict(doc, updated_at=None), path)
        quality = editor.call("library.validate", bundled=True)
        require(quality["valid"] == 350 and not quality["issues_total"], quality["by_code"])
    finally:
        editor.close()
    return cards, dict(generazione=result["generation"], validazione=quality)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalogo", type=Path)
    args = parser.parse_args()
    base = ROOT / ".local/Pittogrammi-L13"
    output = ROOT / ".local/Pittogrammi-L14"
    require(not output.exists(), f"Destinazione esistente {output}")
    rows = read(base / "Registro.csv")
    review_file = ROOT / "docs/semantica_l14.csv"
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        resources = work / "resources"
        shutil.copytree(base / "resources", resources, ignore=shutil.ignore_patterns("._*", ".DS_Store"))
        cards, report = apply_review(resources, args.catalogo.resolve(), rows, read(review_file), work / "data")
        output.mkdir()
        shutil.copytree(resources, output / "resources", copy_function=shutil.copyfile)
    with (output / "Registro.csv").open("w", encoding="utf-8-sig", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)
    shutil.copyfile(review_file, output / "Semantica.csv")
    write(output / "Verifica.json", report)
    (output / "Revisione.html").write_text(
        '<!doctype html><html lang="it"><meta charset="utf-8"><title>Revisione semantica</title>'
        '<style>body{font:18px system-ui;margin:2em}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:1em}'
        'article{padding:1em;border:1px solid #679}img{width:100%;height:130px;object-fit:contain}</style>'
        '<h1>Revisione semantica</h1><p>Sergio Palao · ARASAAC · Governo di Aragona · CC BY-NC-SA 4.0. '
        'Immagini singole o affiancate. <a href="Registro.csv">Fonti dei pittogrammi</a></p><main>'
        + "".join(cards) + "</main></html>", encoding="utf-8")
    print(output)


if __name__ == "__main__":
    main()
