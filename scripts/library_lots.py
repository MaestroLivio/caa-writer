"""L11. Genera solo proposte separate dagli originali, tramite l'Editor Universale."""
import argparse
import collections
import json
from pathlib import Path
import shutil
import tempfile
import xml.etree.ElementTree as ET

from pilot_review import require_original_catalog, ROOT, RES, Editor, assets, digest, isolated, load, read_csv, write

# Accenti riservati alla struttura. Conservare i fondi semantici delle tessere.
PALETTE = {
    "agende": ("#125164", "#EFF8FA", "Sequenze e spunte"),
    "stampabili": ("#314155", "#F5F7FA", "Contorni e dialoghi"),
    "comportamentali": ("#54367C", "#F5F0FC", "Scelte e progressi"),
    "aac": ("#115951", "#ECF8F5", "Navigazione e comunicazione"),
    "schede": ("#234D85", "#EFF5FE", "Consegne e risposte"),
    "teacch": ("#195C40", "#EFF8F3", "Passi e completamento"),
    "storie-sociali": ("#803252", "#FFF2F6", "Lettura e anticipazione"),
    "giochi": ("#774611", "#FFFAEC", "Scelta e ritorno"),
    "storie-caa": ("#403A89", "#F4F2FF", "Frasi e navigazione"),
}
NAV = {"navigate", "home", "back"}


def plan(doc, category):
    dark, light, _ = PALETTE[category]
    ops = []
    story = category.startswith("storie-")
    for j, page in enumerate(doc["pages"]):
        pid = page["id"]
        elements = page["elements"]
        by_id = {e["id"]: e for e in elements}
        for e in elements:
            key, kind = e["id"], e["kind"]
            if e["locked"] or not e["visible"]:
                continue
            action = (e["action"] or {}).get("type")
            meta = e.get("metadata") or {}
            base = dict(page=pid, id=key)
            style = {}
            hint = ""
            if action in NAV:
                style.update(border_width=1.2, border_radius=3, border_style="solid", border_color=dark)
                hint = {"home":"Torna all’inizio", "back":"Torna alla pagina precedente",
                        "navigate":"Apri la pagina collegata"}[action]
            elif kind in ("title", "badge") and key.startswith("hdr-"):
                style.update(background=dark, color="#FFFFFF", border_color=dark, border_radius=2)
            elif kind == "instruction" or key.endswith("-instruction"):
                style.update(color=dark, background=light, border_width=.45, border_style="solid",
                             border_color=dark, border_radius=1.8)
            elif kind == "text_box":
                style.update(border_color=dark, border_width=.55, border_style="solid", border_radius=2)
                if e["style"]["background"] in ("", "#f8fafc", "#ffffff"):
                    style.update(background=light, color="#152F42")
            elif kind == "speech":
                style.update(border_width=.8, border_color=dark, color="#142D40", background="#FFFFFF")
            elif kind == "shape" and key.startswith("panel-"):
                style.update(border_color="#496078", border_width=.65)
            elif kind in ("checkbox","answer_line","token_slot"):
                style.update(border_color=dark, border_width=.6, border_style="solid")
                if kind=="checkbox" and not action:
                    if isinstance(meta.get("correct"),bool) and meta.get("group"):
                        ops.append(dict(op="set_action",**base,action=dict(type="toggle")))
                    elif category in ("agende","teacch","stampabili") and not meta:
                        label = by_id.get("t"+key[1:]) if key.startswith("c") else None
                        if key.startswith("check-"):
                            label=by_id.get("step-slot-"+key[6:])
                        if label and label["text"].strip():
                            patch=dict(metadata=dict(checklist=True))
                            if not e["spoken_text"]:
                                patch["spoken_text"]=label["text"]
                            ops.append(dict(op="update_element",**base,patch=patch))
                            ops.append(dict(op="set_action",**base,action=dict(type="toggle")))
                            hint=label["text"]
            elif kind == "symbol":
                # Non spostare né ricolorare simboli o celle già appresi.
                if category!="aac" or not any((v["action"] or {}).get("type") in NAV for v in elements):
                    style.update(border_radius=3, border_width=.75 if category=="stampabili" else 1.05)
                    if e["style"]["border_color"] in ("#64748b","#94a3b8"):
                        style["border_color"]=dark
            elif kind=="question":
                style.update(color=dark)
            elif kind=="text" and key.endswith("-title") and not e["style"]["background"]:
                style.update(color=dark)
            if story and kind=="text_box" and e["text"].strip() and not action:
                ops.append(dict(op="set_action",**base,action=dict(type="speak")))
                hint="Ascolta la frase. Continua quando vuoi."
            if category=="stampabili" and kind=="speech" and e["text"] and not action:
                ops.append(dict(op="set_action",**base,action=dict(type="speak")))
                hint="Ascolta la battuta."
            if hint and not meta.get("guide_step"):
                ops.append(dict(op="set_guide_step",**base,step=hint))
            changes={k:v for k,v in style.items() if e["style"].get(k)!=v}
            if changes:
                ops.append(dict(op="set_style",**base,style=changes))
        if story:
            assert doc["page"]["orientation"]=="portrait" and page["layout"]=="absolute"
            assert all(e["y_mm"]+e["h_mm"]<=255 or e["y_mm"]>=276 for e in elements)
            if j:
                add_nav(ops,pid,"precedente","Indietro",doc["pages"][j-1]["id"],10,light,dark)
            last=j==len(doc["pages"])-1
            add_nav(ops,pid,"avanti","Torna all’inizio" if last else "Continua",
                    doc["pages"][0 if last else j+1]["id"],111,dark,"#FFFFFF")
    assert 0<len(ops)<=500, (doc["id"],len(ops))
    return ops


def add_nav(ops,pid,key,text,target,x,bg,fg):
    element=dict(kind="button",id="l11-"+key,absolute=True,disposition="free",text=text,
                 spoken_text=text,x_mm=x,y_mm=258,w_mm=89,h_mm=15,
                 action=dict(type="navigate",target_page=target),
                 style=dict(font_size=4.5,bold=True,align="center",valign="middle",
                            color=fg,background=bg,border_color="#294357",border_style="solid",
                            border_width=.5,border_radius=2))
    ops.append(dict(op="add_element",page=pid,element=element))


def groups():
    manifest=json.loads((RES/"library/manifest.json").read_text())
    skip={c["materiale"] for c in read_csv("attribuzioni_piloti.csv")}
    seen=set()
    for cat in PALETTE:
        group=[]
        for entry in manifest["entries"]:
            if entry["category_id"]!=cat or entry["id"] in skip:
                continue
            assert entry["id"] not in seen
            seen.add(entry["id"])
            group.append(entry)
            if len(group)==5:
                yield group
                group=[]
        if group:
            yield group
    assert len(seen)==340 and len(skip)==10


def verify(old,new,ops):
    assert old["id"]==new["id"] and old["licenses"]==new["licenses"]
    assert old["metadata"]==new["metadata"] and old["page"]==new["page"]
    destinations={p["id"] for p in old["pages"]}
    for a,b in zip(old["pages"],new["pages"],strict=True):
        assert {k:v for k,v in a.items() if k!="elements"}=={k:v for k,v in b.items() if k!="elements"}
        after={e["id"]:e for e in b["elements"]}
        assert len(after)==len(a["elements"])+sum(c["op"]=="add_element" and c["page"]==a["id"] for c in ops)
        for e in a["elements"]:
            f=after[e["id"]]
            allowed={"style","action","metadata","spoken_text"}
            assert all(f[k]==v for k,v in e.items() if k not in allowed), (old["id"],e["id"])
            if e.get("action"):
                assert e["action"]==f["action"]
            if e.get("spoken_text"):
                assert e["spoken_text"]==f["spoken_text"]
            for k,v in (e.get("metadata") or {}).items():
                assert f["metadata"][k]==v
        for c in ops:
            if c["page"]!=a["id"]:
                continue
            if c["op"]=="add_element":
                el=after[c["element"]["id"]]
                assert el["action"]["target_page"]==c["element"]["action"]["target_page"] in destinations
                assert el["text"]==c["element"]["text"]
            elif c["op"]=="set_action":
                assert after[c["id"]]["action"]["type"]==c["action"]["type"]
            elif c["op"]=="set_guide_step":
                assert after[c["id"]]["metadata"]["guide_step"]==c["step"]
            elif c["op"]=="set_style":
                for k,v in c["style"].items():
                    val=after[c["id"]]["style"][k]
                    assert val==v or isinstance(v,(int,float)) and abs(val-v)<.0001


def batch(tmp,rows,n,dest,issues):
    cat=rows[0]["category_id"]
    name=f"{n:02d}-{cat}"
    print(name,flush=True)
    isolated(tmp,rows)
    root=tmp/"isolata"
    editor=Editor(tmp/"data",root,True)
    result=[]
    try:
        if n==1:
            methods=json.dumps(editor.call("app.capabilities"))
            assert all("dev.library."+op in methods for op in ("propose","commit","rollback","history"))
            editor.call("app.status")
            assert editor.call("dev.library.packages")
        assert editor.call("dev.library.history")["revision"] is None
        edits=[]
        originals=[]
        baseline=[]
        for entry in rows:
            path=entry["path"]
            doc=editor.call("dev.library.open",path=path)["document"]
            assert doc["id"]==entry["id"] and digest(root/path)==digest(RES/path)
            originals.append(doc)
            edits.append(dict(op="edit",path=path,commands=plan(doc,cat)))
            pg=doc["pages"][0]
            baseline.append(dict(op="edit",path=path,commands=[
                dict(op="set_style",page=pg["id"],id=pg["elements"][0]["id"],style={})]))
        before=editor.call("dev.library.propose",change=dict(op="batch",edits=baseline))
        change=dict(op="batch",edits=edits)
        proposal=editor.call("dev.library.propose",change=change)
        assert not proposal["saved"]
        for i,(a,b,entry) in enumerate(zip(before["items"],proposal["items"],rows,strict=True)):
            assert a["path"]==b["path"]==entry["path"]
            assert a["pages"]==b["pages"]==entry["pages"]
            assert not [w for w in b["warnings"] if w not in a["warnings"]],(entry["id"],b["warnings"][:2])
            pages=[]
            for j,(left,right) in enumerate(zip(a["page_svgs"],b["page_svgs"],strict=True)):
                x,y=ET.fromstring(left),ET.fromstring(right)
                assert x.attrib["viewBox"]==y.attrib["viewBox"]
                assert all(t in list(y.itertext()) for t in x.itertext() if t.strip())
                pages.append(left!=right)
            assert len(pages)==a["pages"] and any(pages), entry["id"]
            result.append(dict(id=entry["id"],title=entry["title"],path=entry["path"],lot=name,
                               folder=f"{name}/{i+1:02d}",category=cat,pages=pages,
                               revision=b["revision"],original=digest(RES/entry["path"]),
                               warnings=b["warnings"],issues=issues[entry["id"]],
                               commands=len(edits[i]["commands"])))
        committed=editor.call("dev.library.commit",change=change,revision=proposal["revision"],confirm=True)
        assert committed["saved"]
        try:
            for i,c in enumerate(result):
                path=root/c["path"]
                reopened=editor.call("dev.library.open",path=c["path"])["document"]
                verify(originals[i],reopened,edits[i]["commands"])
                assert assets(RES/c["path"])==assets(path)
                c["sha256"]=digest(path)
                assert c["sha256"]!=c["original"]
                out=tmp/"output"/f"{i+1:02d}"
                out.mkdir(parents=True)
                for source,target in [(RES/c["path"],"Prima"),(path,"Proposta")]:
                    shutil.copyfile(source,out/(target+".caadoc"))
                for label,preview in [("a",before),("b",proposal)]:
                    for j,svg in enumerate(preview["items"][i]["page_svgs"]):
                        (out/f"{label}{j}.svg").write_text(svg,encoding="utf-8")
        finally:
            revision=editor.call("dev.library.history")["revision"]
            assert revision==committed["generation"]
            undo=editor.call("dev.library.rollback",revision=revision,target=revision,confirm=True)
            assert undo["saved"]
            for c in result:
                assert digest(root/c["path"])==digest(RES/c["path"])==c["original"]
        write(tmp/"output"/"Lotto.json",dict(revision=proposal["revision"],generation=revision,
              rollback=editor.call("dev.library.history")["revision"],change=change,items=result))
        shutil.copytree(tmp/"output",dest/name)
    finally:
        editor.close()


def run(dest,limit):
    require_original_catalog()
    issues=collections.defaultdict(list)
    for row in read_csv("libreria_avvisi.csv"):
        issues[row["documento"]].append(row)
    dest.mkdir(parents=True,exist_ok=True)
    for n,rows in enumerate(groups(),1):
        if limit and n>limit:
            break
        folder=dest/f"{n:02d}-{rows[0]['category_id']}"
        if folder.exists():
            log=json.loads((folder/"Lotto.json").read_text())
            assert log["rollback"]
            for c,e in zip(log["items"],rows,strict=True):
                assert e["id"]==c["id"] and c["original"]==digest(RES/e["path"])
                assert c["sha256"]==digest(dest/c["folder"]/"Proposta.caadoc")
            continue
        with tempfile.TemporaryDirectory(prefix="caa-lotto-") as tmp:
            batch(Path(tmp).resolve(),rows,n,dest,issues)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--limit",type=int)
    args=parser.parse_args()
    if not __debug__:
        parser.error("Eseguire con le verifiche Python attive")
    run(ROOT/".local"/"Lotti-L11",args.limit)
