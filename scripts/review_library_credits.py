"""Raggruppa le evidenze locali. Non assegna licenze o attribuzioni."""
import argparse
from collections import defaultdict
import csv
import io
import json
from pathlib import Path
import re
import zipfile

from audit_library_credits import ROOT, inventory

PILOTS = """boards.agenda-tempo pilota_quaderno_comunicazione lib_seq_zaino_verticale
pilota_token_board pilota_abbinamento pilota_sillabe_immagini lib_sto_supermercato
pilota_libro_caa pilota_teacch_sequenza velcro_token_board""".split()


def evidence(rows, root, core):
    names = sorted({Path(r[2]).name for r in rows})
    if len(names) > 1:
        return "identificativi multipli", ""
    match = re.fullmatch(r"arasaac\.picto\.(\d+)\.svg", names[0])
    if match:
        return "numero nel nome", match[1]
    symbol = names[0].removesuffix(".svg")
    if symbol in core:
        with zipfile.ZipFile(root / rows[0][1]) as archive:
            embedded = archive.read(rows[0][2])
        local = core[symbol].read_bytes()
        if local == embedded:
            return "Core identico", symbol
        if local.strip() == embedded.strip():
            return "Core uguale senza spazi esterni", symbol
        return "Core diverso", symbol
    return "nome senza riscontro", ""


def reports(root):
    pack = root / "symbol-packs/core"
    core = {s["id"]: pack / s["file"] for s in
            json.loads((pack / "manifest.json").read_text(encoding="utf-8"))["symbols"]}
    groups = defaultdict(list)
    by_doc = defaultdict(list)
    catalog = json.loads((root / "library/manifest.json").read_text(encoding="utf-8"))
    missing = set(PILOTS) - {entry["id"] for entry in catalog["entries"]}
    if missing:
        raise ValueError(f"Piloti assenti: {sorted(missing)}")
    for row in inventory(root):
        groups[row[3]].append(row)
        by_doc[row[0]].append(row[3])
    summary = [["sha256", "occorrenze", "documenti", "nomi", "indizio", "id_candidato", "piloti", "stato"]]
    conflicts = set()
    for digest, rows in sorted(groups.items()):
        docs = {r[0] for r in rows}
        names = sorted({Path(r[2]).name for r in rows})
        clue, candidate = evidence(rows, root, core)
        if len(names) > 1:
            conflicts.add(digest)
        summary.append([digest, len(rows), len(docs), "|".join(names), clue, candidate,
                        "|".join(sorted(docs.intersection(PILOTS))), "da verificare"])
    pilots = [["materiale", "occorrenze", "asset_distinti", "hash_con_piu_nomi", "revisione_asset"]]
    for doc in PILOTS:
        assets = set(by_doc[doc])
        pilots.append([doc, len(by_doc[doc]), len(assets), len(assets & conflicts),
                       "da verificare" if assets else "nessun asset incorporato"])
    return {"attribuzioni_per_hash.csv": summary, "attribuzioni_piloti.csv": pilots}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, rows in reports(ROOT).items():
        buffer = io.StringIO()
        csv.writer(buffer, lineterminator="\n").writerows(rows)
        path = ROOT.parent / "docs" / name
        data = buffer.getvalue().encode("utf-8")
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                raise SystemExit(f"Inventario non aggiornato: {name}")
        else:
            path.write_bytes(data)
        print(name, len(rows) - 1)
