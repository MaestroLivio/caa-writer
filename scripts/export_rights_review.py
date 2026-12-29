"""Trasforma la risposta audit_rights della CLI in prospetti locali di revisione."""
import argparse
from collections import Counter
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KIND = {"exact":"Riscontro unico", "ambiguous":"Ambiguo", "unmatched":"Senza riscontro ARASAAC"}
STATE = {"pending":"Da esaminare","blocked":"Blocco motivato","documented":"Fonte documentata"}


def export(response, dest):
    rights = response["rights"]
    if response["saved"] or response["distributable"] or not rights:
        raise ValueError("È richiesta una verifica in sola lettura della bozza")
    items = rights["items"]
    with (ROOT/"docs/attribuzioni_piloti.csv").open(encoding="utf-8") as file:
        pilots = [row["materiale"] for row in csv.DictReader(file)]
    documents = {d["id"]:d for d in rights["documents"]}
    if not set(pilots).issubset(documents):
        raise ValueError("Richiedere audit_rights con all_packages=true e i dieci piloti attivi")
    if len(items)!=sum(d["count"] for d in documents.values()):
        raise ValueError("Numero di allegati incoerente")
    dest.mkdir(parents=True,exist_ok=False)

    def save(name, header, rows):
        with (dest/name).open("w",encoding="utf-8-sig",newline="") as out:
            writer=csv.writer(out)
            writer.writerow(header)
            for row in rows:
                writer.writerow(["'"+s if isinstance(s,str) and s.lstrip().startswith(("=","+","-","@")) else s for s in row])

    header=["Pacchetto","Materiale","Allegato","SHA-256","Riscontro","ID ARASAAC locali",
            "URL candidati","Nomi con la stessa impronta","Core","Stato","Nota","Distribuzione"]
    def describe(item):
        hint={"identical":"Identico","outer_whitespace":"Uguale solo senza spazi esterni"}.get(item["core_hint"],"")
        return [item["package_id"],item["document_id"],item["asset"],item["sha256"],KIND[item["kind"]],
                " | ".join(map(str,item["candidates"])),
                " | ".join(f"https://arasaac.org/pictograms/{i}" for i in item["candidates"]),
                " | ".join(item["names"]),hint,STATE[item["status"]],(item["record"] or {}).get("note",""),"Sospesa"]

    save("Occorrenze.csv",header,map(describe,items))
    save("Eccezioni.csv",header,(describe(i) for i in items if i["kind"]!="exact"))
    save("Allegati-piloti.csv",header,(describe(i) for i in items if i["document_id"] in pilots))
    save("Eccezioni-piloti.csv",header,(describe(i) for i in items
                                     if i["document_id"] in pilots and i["kind"]!="exact"))
    def totals(key):
        rows=[i for i in items if i["document_id"]==key]
        counts=Counter(r["kind"] for r in rows)
        return [documents[key]["package_id"],key,len(rows),len({r["sha256"] for r in rows}),
                *(counts[k] for k in KIND),sum(r["status"]=="documented" for r in rows),"Sospesa"]
    columns=["Pacchetto","Materiale","Occorrenze","File distinti",*KIND.values(),"Documentate","Distribuzione"]
    save("Piloti.csv",columns,map(totals,pilots))
    save("Materiali.csv",columns,map(totals,documents))
    print(len(items),rights["counts"],rights["unique"],"impronte")
    print("File confrontati",rights["catalog"],"voci mancanti",rights["missing"])


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("response",type=Path)
    parser.add_argument("dest",type=Path)
    args=parser.parse_args()
    export(json.loads(args.response.read_text(encoding="utf-8")),args.dest)
