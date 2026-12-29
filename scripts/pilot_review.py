"""Dieci copie di lavoro L10. Il solo autore dei documenti è l'Editor universale via CLI."""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "resources"
CLI = ROOT / "src-tauri/target/debug/caa-cli"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_csv(name):
    with (ROOT / "docs" / name).open(encoding="utf-8") as file:
        return list(csv.DictReader(file))


def write(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")


class Editor:
    def __init__(self, work, resources=RES, dev=False):
        self.work = work.resolve()
        self.process = subprocess.Popen(
            [CLI, "--no-bridge", *(["--dev-library"] if dev else []), "--access", "admin" if dev else "write", "--data-dir", self.work,
             "--resources", resources, "rpc"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.n = 0

    def call(self, method, **params):
        self.n += 1
        request = dict(id=self.n, method=method, params=params)
        print(json.dumps(request), file=self.process.stdin, flush=True)
        reply = json.loads(self.process.stdout.readline())
        if reply.get("id") != self.n or not reply.get("ok"):
            raise RuntimeError((method, reply.get("error")))
        return reply["result"]

    def pdf(self, path, out):
        self.call("document.export", path=str(path.resolve()), format="pdf", out=str(out.resolve()))

    def close(self):
        self.process.stdin.close()
        self.process.wait(timeout=30)


def require_original_catalog():
    packages=json.loads((RES/"library/manifest.json").read_text())["packages"]
    if len(packages)!=9 or any(p["version"]!="2026.11" for p in packages):
        raise ValueError("Le proposte L10/L11 richiedono la base 2026.11 del commit 8cb7bd2.")


def prepare(work):
    require_original_catalog()
    manifest = json.loads((RES / "library/manifest.json").read_text())
    entries = {item["id"]: item for item in manifest["entries"]}
    projects = work / "projects"
    projects.mkdir(parents=True, exist_ok=False)
    cases = []
    for i, row in enumerate(read_csv("attribuzioni_piloti.csv"), 1):
        key = row["materiale"]
        entry = entries[key]
        source = RES / entry["path"]
        name = f"{i:02d}-{key}"
        shutil.copyfile(source, projects / (name + ".caadoc"))
        cases.append(dict(name=name, path=entry["path"], id=key, sha256=digest(source), rights=row))
    write(work / "cases.json", cases)
    editor = Editor(work)
    try:
        for case in cases:
            name = case["name"]
            print(name, flush=True)
            editor.pdf(projects / (name + ".caadoc"), work / (name + ".pdf"))
    finally:
        editor.close()


def load(path):
    with zipfile.ZipFile(path) as archive:
        return json.loads(archive.read("document.json"))["universal"]


def commands(case, doc):
    ops = []
    pages = doc["pages"]
    for j, page in enumerate(pages):
        pid = page["id"]
        elements = page["elements"]
        by_id = {e["id"]: e for e in elements}

        def op(kind, key, **params):
            if key in by_id and by_id[key]["locked"]:
                raise ValueError(f"{pid}/{key} bloccato")
            ops.append(dict(op=kind, page=pid, id=key, **params))

        def style(key, **params):
            op("set_style", key, style=params)

        def patch(key, **params):
            op("update_element", key, patch=params)

        def say(key, text):
            op("set_text", key, text=text, spoken_text=text)

        def guide(key, step):
            op("set_guide_step", key, step=step)

        def action(key, kind):
            op("set_action", key, action=dict(type=kind))

        def button(key, text, x, y, w, h, dest=None, group=None, number=None):
            data = dict(id=key, kind="button", text=text, spoken_text=text,
                        disposition="free", absolute=True, x_mm=x, y_mm=y, w_mm=w, h_mm=h,
                        style=dict(font_size=4, align="center", valign="middle", bold=True,
                                   color="#123C50", background="#ECF6F9", border_color="#245B70",
                                   border_width=0.5, border_radius=2, border_style="solid"))
            if dest is not None:
                data["action"] = dict(type="navigate", target_page=dest)
            elif group:
                data["action"] = dict(type="toggle")
                data["metadata"] = dict(checklist=True) if case == 3 else dict(group=group)
                data["spoken_text"] = f"Passo {number}. {text}"
            else:
                data["action"] = dict(type="speak")
            ops.append(dict(op="add_element", page=pid, element=data))

        def order(keys):
            for rank, key in enumerate(keys, 1):
                op("set_reading_order", key, order=rank)

        if case == 1 and not j:
            for key in ["c1", "c2"]:
                style(key, border_width=1.2, border_color="#084E61", border_radius=3)

        elif case == 2:
            nav = []
            for footer in (e for e in elements if e["id"].startswith("footer")):
                say(footer["id"], footer["text"].replace("di 10", "di 11"))
            if pid == "core_vocabolario":
                ops.append(dict(op="add_element",page=pid,element=dict(
                    id="footer-11",kind="text",text="CAA Writer · CC BY-NC-SA 4.0 · pagina 11 di 11",
                    absolute=True,x_mm=10,y_mm=281,w_mm=188,h_mm=4,
                    style=dict(font_size=3.2,color="#475569"))))
            for e in elements:
                k = e["id"]
                kind = (e.get("action") or {}).get("type")
                if pid == "core_vocabolario" and kind == "append":
                    patch(k, absolute=False)
                if kind in ("home", "back", "navigate"):
                    nav.append(k)
                    if kind in ("home", "back") or k == "core_vocabolario_link":
                        patch(k, x_mm=10 if kind != "back" else 61, y_mm=263, w_mm=47, h_mm=13)
                        op("apply_component", k, preset="step")
                        style(k, bold=True, font_size=4)
                        guide(k, "Torna alla pagina precedente" if kind == "back" else
                              "Apri il vocabolario" if kind == "navigate" else "Torna all’inizio")
                    else:
                        style(k, border_color="#11615C", border_width=0.75, border_radius=3)
            if pid == "core_vocabolario":
                ops.append(dict(op="update_page", id=pid,
                                patch=dict(grid={**page["grid"], "content_height_mm": 245, "rows": 6})))
            order([e["id"] for e in elements if e["id"] not in nav and not e["id"].startswith("footer")] + nav)

        elif case == 3:
            keys = []
            for e in elements:
                k = e["id"]
                keys.append(k)
                if k.endswith("-instruction"):
                    say(k, "Tocca ogni oggetto per ascoltare il nome. Controlla la lista in basso.")
                    style(k, font_size=4.5, color="#164265")
                elif k.endswith("-field-title"):
                    say(k, "Ultimi tre oggetti")
                elif k.endswith("-title"):
                    op("apply_component", k, preset="heading")
                    style(k, font_size=6, bold=True, align="center")
                elif e["kind"] == "symbol":
                    n = int(k[-1]) + 4*j
                    guide(k, f"{n} di 7 · Metti nello zaino")
                    op("apply_component", k, preset="card")
                    name = f"controllo-{n}"
                    button(name, e["text"], 10+48*(int(k[-1])-1), 201, 45, 16, group=name, number=n)
            button("lista", "Lista di controllo · Tocca per segnare o togliere la spunta", 10, 184, 189, 12)
            dest = pages[1-j]["id"]
            button("cambia", "Continua" if not j else "Torna ai primi quattro", 10, 231, 90, 15, dest)
            order(keys + ["lista"] + [f"controllo-{n}" for n in (range(1,5) if not j else range(5,8))] + ["cambia"])

        elif case == 4:
            op("apply_component", "goal", preset="step")
            style("goal", bold=True, font_size=5)
            op("apply_component", "reward", preset="card")
            for n in range(5):
                k = f"token-{n}"
                patch(k, spoken_text=f"Gettone {n+1} di 5")
                guide(k, f"Dopo l’attività {n+1}")
                style(k, border_color="#875414", background="#FFFAEA")
                action(f"act-{n}-check", "toggle")
                patch(f"act-{n}-check", spoken_text=f"Attività {n+1} completata")
            button("avanzamento", "Gettoni raccolti", 10, 53, 190, 8)
            button("attivita", "Attività da completare", 10, 181, 190, 8)
            order(["hdr-title-1","goal","hdr-sub-1","attivita"] +
                  [f"act-{n}" for n in range(5)] + ["avanzamento"] +
                  [f"token-{n}" for n in range(5)] + ["reward"])

        elif case == 5:
            if not j:
                say("instr", "Su carta scrivi la lettera. Sullo schermo scegli «Inizia» e tocca una risposta.")
                button("inizia", "Inizia", 62, 255, 86, 15, "verifica")
                for n in range(5):
                    patch(f"env-{n}", x_mm=127)
                    patch(f"env-{n}-label", x_mm=164, w_mm=36)
                    style(f"env-{n}-label", font_size=3.8, bold=True)
            else:
                for n in range(5):
                    animal = f"q-{n}-animal"
                    action(animal, "speak")
                    guide(animal, "Ascolta il nome, poi scegli l’ambiente")
                    patch(f"q-{n}-label", x_mm=39, w_mm=22)
                    style(f"q-{n}-label", font_size=3.4)
                    for m in range(5):
                        k = f"q-{n}-opt-{m}"
                        patch(k, x_mm=62+27.6*m, w_mm=26.5, h_mm=18)
                        style(k, font_size=3.1, background="#F1F8FF", border_color="#366489")
                button("torna", "Rivedi gli animali", 55, 256, 100, 14, "home")

        elif case == 6 and not j:
            say("instr", "Guarda la figura. Scegli una sillaba e scrivi la parola sulla riga.")
            style("instr", background="#E7F5F1", color="#163E37", border_color="#286454")
            for n in range(6):
                # Alternare le posizioni senza riscrivere ID, soluzioni e associazioni.
                shift = [1,0,2,2,1,0][n]
                for m in range(3):
                    k = f"item-{n}-choice-{m}"
                    patch(k, x_mm=88+26*((m+shift)%3))
                    action(k, "toggle")
                    style(k, background="#F1F8FF", border_color="#366489", font_size=4)
                style(f"item-{n}-line", border_color="#163F59", border_width=0.5)

        elif case in (7, 8):
            reading = []
            for e in elements:
                k = e["id"]
                if case == 7 and k.startswith("hdr-sub-"):
                    patch(k, y_mm=23 if j != 5 else 32)
                    say(k, "Leggi una frase alla volta.")
                if e["kind"] == "text_box":
                    action(k, "speak")
                    op("apply_component", k, preset="card")
                    style(k, font_size=5.5 if case==7 else 5)
                    guide(k, "Tocca per ascoltare. Continua quando vuoi.")
                    reading.append(k)
                if case == 8 and k.endswith("-strip"):
                    reading.insert(0,k)
            if j:
                button("precedente", "Indietro", 10, 253, 53, 15, pages[j-1]["id"])
            if j+1 < len(pages):
                label = "Continua"
                if case == 7:
                    label = ["Inizio della spesa","La lista","Alla cassa","A casa","Nota per l’adulto"][j]
                elif j == 4:
                    label = "Domande"
                button("avanti", label, 111, 253, 89, 15, pages[j+1]["id"])
            else:
                button("avanti", "Torna all’inizio", 111, 253, 89, 15, "home")
            order([e["id"] for e in elements if e["kind"] in ("title","subtitle")] + reading +
                  (["precedente"] if j else []) + ["avanti"])

        elif case == 9 and not j:
            style("step-3-sym", font_size=3.3)
            say("q-2", "Come so di aver finito?\nOgni passo è segnato come fatto.")
            say("hdr-sub-1", "Per ogni passo scegli lo stato. Puoi cambiarlo quando vuoi.")
            for n in range(5):
                prefix = f"step-{n}"
                patch(prefix+"-text", y_mm=90+32*n, w_mm=144)
                for m, label in enumerate(["Da fare","In corso","Fatto"]):
                    k = prefix+["-todo","-doing","-done"][m]
                    x = 56+48*m
                    y = 103+32*n
                    if m < 2:
                        button(k, label, x, y, 44, 13, group=prefix, number=n+1)
                    else:
                        patch(k, x_mm=x, y_mm=y, w_mm=44, h_mm=13,
                              metadata={**(by_id[k]["metadata"] or {}), "group":prefix},
                              spoken_text=f"Passo {n+1} completato")
                        action(k, "toggle")
                        style(k, background="#ECF6F9", border_color="#245B70", font_size=4)
            order([f"step-{n}-{suffix}" for n in range(5) for suffix in ("text","todo","doing","done")])

        elif case == 10:
            for n in range(1,6):
                k = f"cut-token-{n}"
                op("apply_component", k, preset="print")
                style(k, border_width=0)
                op("set_cut_zone", k, enabled=True)
            button("misura", "Gettoni 18 × 18 mm · Stampa al 100%", 10, 116, 144, 14)
    return ops


def assets(path):
    with zipfile.ZipFile(path) as archive:
        return {name: hashlib.sha256(archive.read(name)).hexdigest() for name in archive.namelist()
                if name.startswith("assets/") or name in ("preferences.json","licenses.json")}


def isolated(work, cases):
    root = work / "isolata"
    for folder in ("dictionaries","symbol-packs/core"):
        shutil.copytree(RES / folder, root / folder, ignore=shutil.ignore_patterns("._*"))
    (root / "library/previews").mkdir(parents=True)
    for name in ["library/manifest.json"] + [c["path"] for c in cases]:
        (root / name).parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(RES/name,root/name)


def stage(work, selected=None):
    work = work.resolve()
    cases = json.loads((work / "cases.json").read_text())
    root = work / "isolata"
    if not root.exists():
        isolated(work,cases)
    if root.is_symlink() or root.resolve()==RES.resolve() or (root/"library").is_symlink():
        raise ValueError("Richiesta libreria di prova separata")
    editor = Editor(work,root,True)
    try:
        caps = json.dumps(editor.call("app.capabilities"))
        assert all("dev.library."+op in caps for op in ("propose","commit","rollback"))
        editor.call("app.status")
        assert editor.call("dev.library.packages")
        for i, c in enumerate(cases,1):
            if selected and i not in selected:
                continue
            original = work/"projects"/(c["name"]+".caadoc")
            path = root/c["path"]
            assert digest(original)==digest(path)==c["sha256"]
            before = load(original)
            ops = commands(i,before)
            change = dict(op="edit",path=c["path"],commands=ops)
            proposal = editor.call("dev.library.propose", change=change)
            assert not proposal["saved"] and len(proposal["page_svgs"])==len(before["pages"])
            assert digest(path)==c["sha256"]
            folder = work/"copie"/c["name"]
            folder.mkdir(parents=True,exist_ok=True)
            result = editor.call("dev.library.commit",change=change,revision=proposal["revision"],confirm=True)
            assert result["saved"]
            try:
                after = load(path)
                assert assets(original)==assets(path)
                assert before["licenses"]==after["licenses"]
                assert [p["id"] for p in before["pages"]]==[p["id"] for p in after["pages"]]
                for p,q in zip(before["pages"],after["pages"]):
                    new = {e["id"]:e for e in q["elements"]}
                    for e in p["elements"]:
                        for key in ["svg","symbol_id","concept_id","image_asset","grid","audio_asset"]:
                            assert e.get(key)==new[e["id"]].get(key), (i,e["id"],key)
                shutil.copyfile(path,folder/"Proposta.caadoc")
                write(folder/"Revisione.json",dict(**c, change=change, revision=proposal["revision"],
                      generation=result["generation"], warnings=proposal["warnings"], proposed_sha256=digest(path)))
                print(i,len(ops),proposal["warnings"][:2],flush=True)
            finally:
                revision=editor.call("dev.library.history")["revision"]
                assert result["generation"]==revision
                restored=editor.call("dev.library.rollback",revision=revision,target=revision,confirm=True)
                assert restored["saved"] and digest(path)==digest(original)==digest(RES/c["path"])
    finally:
        editor.close()


def render(work, selected=None):
    editor=Editor(work)
    try:
        for i,case in enumerate(json.loads((work/"cases.json").read_text()),1):
            if selected and i not in selected:
                continue
            folder=work/"copie"/case["name"]
            editor.pdf(folder/"Proposta.caadoc",folder/"Proposta.pdf")
            print("PDF",i,flush=True)
    finally:
        editor.close()


def player(work, typescript):
    cases=json.loads((work/"cases.json").read_text())
    docs=[load(work/"copie"/c["name"]/"Proposta.caadoc") for c in cases]
    result=subprocess.run(["node",ROOT/"scripts/check_pilot_player.mjs",typescript],
                          input=json.dumps(docs),text=True,stdout=subprocess.PIPE,check=True)
    write(work/"player.json",json.loads(result.stdout))
    print(result.stdout)


def symbol_results(work, resources):
    editor=Editor(work/"search",resources)
    try:
        for word in REASONS:
            term=word.rstrip("?")
            data=editor.call("search",query=term,limit=4,pack_id="arasaac")
            write(work/"search"/(term+".json"),data)
    finally:
        editor.close()


REASONS = {
    "Indietro":"Confrontare le frecce di ritorno con quelle già apprese. Il comando usa la cronologia.",
    "Home":"Distinguere il ritorno alla prima pagina dalla parola casa. Verificare la riconoscibilità del tasto.",
    "Quando?":"Confrontare i due segni interrogativi temporali con la persona che usa la tavola.",
    "Sono in ritardo":"La frase esprime una situazione personale. Un orologio isolato sarebbe ambiguo.",
    "Promemoria":"Verificare il significato di ricordare un impegno prima di proporre un simbolo.",
    "Sera":"Un’ora precisa o un abito da sera non rappresentano l’intera parte della giornata.",
    "Confermare":"Il risultato sul voto è troppo specifico per la conferma di un impegno.",
    "Avviso":"Distinguere un messaggio da un segnale di pericolo.",
    "Rimandare":"Serve il concetto di spostare un impegno nel tempo.",
    "Feriale":"Richiede un confronto con i giorni festivi e il calendario della persona."
}

NOTES = [
    ("Agenda e tempo", "Due bordi più marcati. Tutti i 98 elementi conservano posizione e azione.", "Valutare le 22 posizioni senza simbolo nel registro allegato."),
    ("Quaderno di comunicazione", "La pagina 11 separa 24 parole prima sovrapposte. I comandi di ritorno hanno spazio dedicato sopra il piè di pagina.", "Provare il passaggio da ciascuna categoria alla pagina iniziale con l’accesso abituale."),
    ("Preparare lo zaino", "Sette oggetti in due pagine. La lista è integrata nella sequenza e segue l’ordine della checklist.", "Provare la lettura dei nomi e il cambio pagina. Tornare alla prima pagina, togliere una spunta e verificare quelle della seconda."),
    ("Token board", "Obiettivo, raccolta dei cinque gettoni, scelta e attività sono distinti. Ogni gettone ha un nome vocale numerato.", "Verificare il significato dei gettoni e il riavvio insieme all’utilizzatore."),
    ("Animali e ambienti", "Inizia porta a cinque domande con cinque scelte ciascuna. Si risponde con un tocco, senza trascinare.", "Provare con tastiera e accesso alternativo. Controllare i nomi degli ambienti."),
    ("Sillabe e immagini", "Sei parole, tre alternative ciascuna. La soluzione compare due volte per posizione. Il feedback arriva dopo la scelta.", "Verificare leggibilità delle sillabe e spazio di scrittura su carta."),
    ("Il supermercato", "La consegna ha uno spazio proprio. I comandi anticipano la tappa successiva e consentono il ritorno.", "Leggere le sette frasi con la persona. Valutare se separare ulteriormente la nota per l’adulto."),
    ("Il gatto e la farfalla", "Prima la sequenza dei pittogrammi, poi la frase da ascoltare. Testi e associazioni preesistenti sono conservati.", "Verificare ritmo, pause e comprensione delle domande finali."),
    ("Sequenza TEACCH", "Cinque passi. Tre stati testuali selezionabili per ciascun passo, senza affidarsi al solo colore.", "Provare il passaggio fra stati e il ritorno a Da fare. Verificare la seconda pagina con i materiali."),
    ("Gettoni da ritagliare", "Cinque contorni tratteggiati di 18 × 18 mm con forbici. Foglio A4 orizzontale.", "Stampare il PDF in bianco e nero al 100%, senza adattamento. Misurare i lati e provare il ritaglio.")
]


def review_positions(work, dest, doc):
    rows=[]
    for row in read_csv("libreria_avvisi.csv"):
        if row["documento"]!=doc["id"]:
            continue
        p=next(p for p in doc["pages"] if p["id"]==row["pagina"])
        e=next(e for e in p["elements"] if e["id"]==row["elemento"])
        word=e["text"]
        result=json.loads((work/"search"/(word.rstrip("?")+".json")).read_text())
        items=result["items"]
        matches=" | ".join(s["symbol_id"]+" · "+s["label"] for s in items)
        rows.append([p["id"],e["id"],word,matches or "Nessun risultato",REASONS[word],"Invariato · da verificare"])
    assert len(rows)==22
    with (dest/"Posizioni.csv").open("w",encoding="utf-8-sig",newline="") as out:
        writer=csv.writer(out)
        writer.writerow(["Pagina","ID","Testo","Ricerca locale ARASAAC (massimo 4)","Motivo","Esito"])
        writer.writerows(rows)


def verify_specific(i,before,after):
    if i==1:
        for a,b in zip(before["pages"],after["pages"]):
            assert a["grid"]==b["grid"]
            for e,f in zip(a["elements"],b["elements"],strict=True):
                assert {k:v for k,v in e.items() if k!="style"}=={k:v for k,v in f.items() if k!="style"}
    if i==2:
        assert sum(len(p["elements"]) for p in before["pages"])==174
        cells=[e for e in after["pages"][-1]["elements"] if not e["absolute"]]
        assert len(set((e["column"],e["row"]) for e in cells))==len(cells)==24
    if i==3:
        entries=json.loads((RES/"library/manifest.json").read_text())["entries"]
        ref=load(RES/next(e["path"] for e in entries if e["id"]=="lib_seq_zaino_checklist"))
        expected=[e["text"] for p in ref["pages"] for e in p["elements"] if e["kind"]=="symbol"]
        actual=[e["spoken_text"] for p in after["pages"] for e in p["elements"] if e["id"].startswith("controllo-")]
        assert actual==[f"Passo {n}. {word}" for n,word in enumerate(expected,1)]
    if i==8:
        for a,b in zip(before["pages"],after["pages"]):
            for e in a["elements"]:
                f=next(v for v in b["elements"] if v["id"]==e["id"])
                assert all(e.get(k)==f.get(k) for k in ("text","spoken_text","symbol_id","grid","svg"))
    if i==10:
        zones=[e for e in after["pages"][0]["elements"] if (e.get("metadata") or {}).get("cut_zone")]
        assert len(zones)==5 and all(e["w_mm"]==e["h_mm"]==18 for e in zones)


def measure_tokens(folder):
    """Misura le linee sul raster PDF senza contare cerchi e forbici."""
    import pymupdf
    from statistics import median
    with pymupdf.open(folder/"Proposta.pdf") as pdf:
        page=pdf[0]
        pix=pymupdf.Pixmap(pdf,page.get_images()[0][0])
        scale=[pix.width/(page.rect.width*25.4/72),pix.height/(page.rect.height*25.4/72)]
        def edge(axis,mm,start):
            center=round(mm*scale[axis])
            scan=round(start*scale[1-axis])
            positions=[]
            for j in range(scan+3,scan+24):
                pts=[k for k in range(center-5,center+6)
                     if max(pix.pixel(k,j) if axis==0 else pix.pixel(j,k))<155]
                if pts:
                    positions.append((sum(pts)/len(pts)+0.5)/scale[axis])
            assert len(positions)>=4
            return median(positions)
        results=[]
        for n in range(5):
            x=10+22*n
            width=edge(0,x+18,140)-edge(0,x,140)
            height=edge(1,158,x)-edge(1,140,x)
            assert max(abs(width-18),abs(height-18))<=0.5
            results.append([n+1,round(width,3),round(height,3)])
        with (folder/"Misure.csv").open("w",newline="") as out:
            writer=csv.writer(out)
            writer.writerow(["Gettone","Larghezza PDF mm","Altezza PDF mm"])
            writer.writerows(results)


def comparison(dest,cards):
    scripts=ROOT/"scripts"
    template=(scripts/"pilot_review.html").read_text()
    template=template.replace("<!--REGISTER-->",(scripts/"pilot_session.html").read_text())
    template=template.replace("/*SESSION*/",(scripts/"pilot_session.js").read_text())
    payload=json.dumps(cards,ensure_ascii=False).replace("<","\\u003c")
    (dest/"Confronto.html").write_text(template.replace("/*DATA*/",payload))


def report(work,dest):
    import pymupdf
    cases=json.loads((work/"cases.json").read_text())
    playback=json.loads((work/"player.json").read_text())
    assert len(cases)==len(playback)==len(NOTES)
    dest.mkdir(parents=True,exist_ok=False)
    cards=[]
    for i,(case,test,note) in enumerate(zip(cases,playback,NOTES),1):
        name=case["name"]
        src=work/"copie"/name
        dst=dest/name
        dst.mkdir()
        original=work/"projects"/(name+".caadoc")
        after=load(src/"Proposta.caadoc")
        log=json.loads((src/"Revisione.json").read_text())
        assert digest(original)==digest(RES/case["path"])==digest(work/"isolata"/case["path"])==case["sha256"]
        assert test["id"]==case["id"]==after["id"]
        assert digest(src/"Proposta.caadoc")==log["proposed_sha256"]
        verify_specific(i,load(original),after)
        if i==1:
            review_positions(work,dst,after)
        for file in ("Proposta.caadoc","Proposta.pdf","Revisione.json"):
            shutil.copyfile(src/file,dst/file)
        shutil.copyfile(work/(name+".pdf"),dst/"Prima.pdf")
        if i==10:
            measure_tokens(dst)
        pages=[]
        with pymupdf.open(dst/"Prima.pdf") as a, pymupdf.open(dst/"Proposta.pdf") as b:
            assert len(a)==len(b)==len(after["pages"])
            for index,(left,right) in enumerate(zip(a,b)):
                assert left.rect==right.rect
                changed=False
                for side,p in [("a",left),("b",right)]:
                    pix=p.get_pixmap(matrix=pymupdf.Matrix(1.45,1.45))
                    if side=="a":
                        first=pix.digest
                    else:
                        changed=first!=pix.digest
                    pix.save(dst/f"{side}{index}.png")
                pages.append(dict(title=after["pages"][index]["title"],changed=changed))
        cards.append(dict(name=name,original=case["sha256"],sha256=log["proposed_sha256"],title=note[0],change=note[1],check=note[2],pages=pages,
                          rights=case["rights"],ops=len(log["change"]["commands"]),**test))
    comparison(dest,cards)
    write(dest/"Risultati.json",cards)
    print("Pagine",sum(len(c["pages"]) for c in cards),"Comandi",sum(c["ops"] for c in cards),
          "Navigazione",sum(c["actions"] for c in cards))


if __name__=="__main__":
    import argparse
    import tempfile
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arasaac-resources",type=Path,required=True)
    parser.add_argument("--typescript",default="typescript")
    parser.add_argument("--name",default="Piloti-L10")
    args=parser.parse_args()
    if Path(args.name).name!=args.name or not args.name or args.name in (".",".."):
        parser.error("Nome della cartella non valido")
    dest=ROOT/".local"/args.name
    if dest.exists():
        parser.error("Cartella esistente. Specificare un nuovo nome.")
    with tempfile.TemporaryDirectory(prefix="caa-piloti-") as tmp:
        work=Path(tmp).resolve()
        prepare(work)
        stage(work)
        render(work)
        symbol_results(work,args.arasaac_resources)
        player(work,args.typescript)
        report(work,dest)
