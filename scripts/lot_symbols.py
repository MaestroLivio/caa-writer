"""Ricerca locale dei simboli da valutare, senza applicazione ai materiali."""
import argparse
import json
from pathlib import Path
import tempfile
from pilot_review import ROOT, Editor, load, write


def positions(folder,card):
    if not card["issues"]:
        return
    doc=load(folder/card["folder"]/"Proposta.caadoc")
    for row in card["issues"]:
        el=next(e for p in doc["pages"] if p["id"]==row["pagina"]
                for e in p["elements"] if e["id"]==row["elemento"])
        if row["cella"]:
            el=next(c for c in el["grid"]["cells"] if c["id"]==row["cella"])
        yield row,el["text"],(el.get("action") or {}).get("type","")


def search(resources,destination):
    folder=ROOT/".local/Lotti-L11"
    words=set()
    for path in folder.glob("*/Lotto.json"):
        for card in json.loads(path.read_text())["items"]:
            words.update(word for _,word,_ in positions(folder,card))
    pack=json.loads((resources/"symbol-packs/arasaac/manifest.json").read_text())["pack"]
    assert pack["id"]=="arasaac"
    results={}
    print(len(words),"etichette",flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        editor=Editor(Path(tmp),resources)
        try:
            for word in sorted(words):
                term=word.strip().rstrip("?")
                matches=editor.call("search",query=term,limit=4,pack_id="arasaac")["items"] if term else []
                results[word]=[dict(id=r["symbol_id"],label=r["label"]) for r in matches
                               if r["symbol_id"].startswith("arasaac.")]
        finally:
            editor.close()
    print(sum(bool(items) for items in results.values()),"etichette con risultati")
    write(destination,dict(pack=pack,results=results))


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("resources",type=Path)
    parser.add_argument("destination",type=Path)
    args=parser.parse_args()
    search(args.resources,args.destination)
