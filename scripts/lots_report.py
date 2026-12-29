"""Indice offline di L11 con verifica degli esiti e delle impronte."""
import argparse
import csv
import json
import shutil
from lot_symbols import positions
from collections import Counter
from pathlib import Path
from library_lots import PALETTE, RES, ROOT, digest, groups, write

LABELS={"set_style":"stili","set_guide_step":"indicazioni","set_action":"azioni",
        "update_element":"caselle aggiornate","add_element":"comandi di navigazione"}


def symbols(folder,cards,resources,search):
    source=resources/"symbol-packs"/"arasaac"
    catalog=json.loads((source/"manifest.json").read_text())
    index={s["id"]:s for s in catalog["symbols"]}
    lookup=json.loads(search.read_text())
    if lookup["pack"]!=catalog["pack"]:
        raise ValueError("Il catalogo ARASAAC è cambiato")
    refs=folder/"Riferimenti"
    refs.mkdir(exist_ok=True)
    records={}
    with (folder/"Pittogrammi.csv").open("w",encoding="utf-8-sig",newline="") as out:
        writer=csv.writer(out)
        writer.writerow(["Lotto","Documento","Pagina","Elemento","Cella","Testo","Azione","Esito","Candidati locali"])
        for c in cards:
            for row,word,action in positions(folder,c):
                hits=lookup["results"][word]
                for hit in hits:
                    item=index[hit["id"]]
                    path=(source/item["file"]).resolve(strict=True)
                    if not path.is_relative_to(source.resolve()) or path.suffix!=".svg":
                        raise ValueError("Percorso non valido")
                    if item["id"] not in records:
                        name=digest(path)+".svg"
                        dest=refs/name
                        if not dest.exists():
                            shutil.copyfile(path,dest)
                        assert digest(dest)==digest(path)
                        records[item["id"]]=dict(item,local="Riferimenti/"+name)
                row.update(text=word,action=action,candidates=[h["id"] for h in hits])
                writer.writerow([c["lot"],c["id"],row["pagina"],row["elemento"],row["cella"],word,action,
                                 "Da valutare" if hits else "Nessun candidato locale",
                                 " | ".join(h["id"]+" · "+h["label"] for h in hits)])
    write(refs/"Fonti.json",dict(pack=catalog["pack"],items=records))
    print("Posizioni con candidati",sum(bool(r["candidates"]) for c in cards for r in c["issues"]),
          "Riferimenti",len(records))
    return records


def report(folder,files,resources,search):
    checks={}
    for path in files:
        for line in path.read_text().splitlines():
            row=json.loads(line)
            assert row["id"] not in checks
            checks[row["id"]]=row
    manifest=json.loads((RES/"library/manifest.json").read_text())
    packages={p["id"]:dict(name=p["name"],theme=PALETTE[p["id"]][2],count=0) for p in manifest["packages"]}
    cards=[]
    for n,entries in enumerate(groups(),1):
        key=f"{n:02d}-{entries[0]['category_id']}"
        log=json.loads((folder/key/"Lotto.json").read_text())
        assert log["generation"] and log["rollback"] and log["generation"]!=log["rollback"]
        for entry,c,edit in zip(entries,log["items"],log["change"]["edits"],strict=True):
            assert c["id"]==entry["id"] and c["path"]==entry["path"]==edit["path"]
            assert c["original"]==digest(RES/c["path"])
            check=checks.pop(c["id"])
            assert c["sha256"]==check["sha256"]
            ops=Counter(cmd["op"] for cmd in edit["commands"])
            assert check["actions"]==ops["set_action"]+ops["add_element"]
            assert len(check["pixels"])==len(c["pages"]) and any(check["pixels"]),c["id"]
            c.update(check)
            c["summary"]=" · ".join(f"{n} {LABELS[k]}" for k,n in ops.items())
            packages[c["category"]]["count"]+=1
            cards.append(c)
    assert not checks and len(cards)==340
    refs=symbols(folder,cards,resources,search)
    payload=json.dumps(dict(cards=cards,packages=packages,refs=refs),ensure_ascii=False).replace("<","\\u003c")
    html=(ROOT/"scripts/library_lots.html").read_text().replace("/*DATA*/",payload)
    (folder/"Confronto.html").write_text(html,encoding="utf-8")
    fields=["lot","id","title","path","original","sha256","revision","commands","actions"]
    with (folder/"Registro.csv").open("w",encoding="utf-8-sig",newline="") as out:
        writer=csv.writer(out)
        writer.writerow(fields+["pagine","differenze_visive","avvisi_simboli","proposta","esito"])
        for c in cards:
            writer.writerow([c[k] for k in fields]+[len(c["pages"]),sum(bool(x) for x in c["pixels"]),
                           len(c["issues"]),c["folder"]+"/Proposta.caadoc","Verifica automatica · revisione umana da svolgere"])
    write(folder/"Risultati.json",cards)
    print("Documenti, pagine, pagine diverse, azioni, comandi, avvisi simboli")
    for cat in [*PALETTE,None]:
        rows=[c for c in cards if not cat or c["category"]==cat]
        print(cat or "totale",len(rows),sum(len(c["pages"]) for c in rows),
              sum(bool(x) for c in rows for x in c["pixels"]),sum(c["actions"] for c in rows),
              sum(c["commands"] for c in rows),sum(len(c["issues"]) for c in rows))


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checks",nargs="+",type=Path)
    if not __debug__:
        parser.error("Eseguire con le verifiche Python attive")
    parser.add_argument("--resources",type=Path,required=True)
    parser.add_argument("--search",type=Path,required=True)
    args=parser.parse_args()
    report(ROOT/".local"/"Lotti-L11",args.checks,args.resources,args.search)
