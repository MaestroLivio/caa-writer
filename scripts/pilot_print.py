"""Schede di osservazione offline. Il foglio gettoni resta quello esportato dall'editor."""
import argparse
import hashlib
import io
import json
from pathlib import Path

import pymupdf
from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.lib.units import mm
from reportlab.lib.utils import simpleSplit
from reportlab.pdfgen.canvas import Canvas

TASKS = {
    "boards.agenda-tempo": "Trova un giorno della settimana, poi torna alla pagina iniziale.",
    "pilota_quaderno_comunicazione": "Apri una categoria, scegli una parola e torna all’inizio. Ripeti con una categoria diversa.",
    "lib_seq_zaino_verticale": "Segna due oggetti nella prima pagina e uno nella seconda. Torna indietro e togli una spunta.",
    "pilota_token_board": "Indica l’obiettivo, segna un’attività e raccogli un gettone. Poi ricomincia.",
    "pilota_abbinamento": "Scegli un animale e indica il suo ambiente senza trascinare. Prova a cambiare risposta.",
    "pilota_sillabe_immagini": "Scegli una figura e completa la parola. Prova anche a scrivere la sillaba sul foglio.",
    "lib_sto_supermercato": "Segui la storia fino alla cassa. Torna alla scena precedente e riprendi il racconto.",
    "pilota_libro_caa": "Leggi una pagina al tuo ritmo. Indica un simbolo e trova la parola corrispondente.",
    "pilota_teacch_sequenza": "Porta un passo da «Da fare» a «In corso», poi a «Fatto». Rimettilo nello stato iniziale.",
    "velcro_token_board": "Prendi un gettone ritagliato e mettilo nello spazio corrispondente. Controlla se entra.",
}


def build(folder):
    cards = json.loads((folder / "Risultati.json").read_text())
    if len(cards) != 10 or {c["id"] for c in cards} != TASKS.keys():
        raise ValueError("Serie pilota incompleta")
    for card in cards:
        path = folder / card["name"] / "Proposta.caadoc"
        if hashlib.sha256(path.read_bytes()).hexdigest() != card["sha256"]:
            raise ValueError(f"Copia cambiata: {card['id']}")
    stream = io.BytesIO()
    c = Canvas(stream, pagesize=A4)
    w, h = A4
    ink, sea, grey = "#142F40", "#075D55", "#526574"
    left = 18*mm
    width = w-2*left

    def text(x, y, value, size=11, bold=False, color=ink, limit=None):
        font = "Helvetica-Bold" if bold else "Helvetica"
        c.setFont(font, size)
        c.setFillColor(HexColor(color))
        for line in simpleSplit(value, font, size, limit or width):
            c.drawString(x, h-y, line)
            y += size*1.35
        return y

    def line(y, x=left, length=width):
        c.setStrokeColor(HexColor("#71838B"))
        c.setLineWidth(.6)
        c.line(x,h-y,x+length,h-y)

    def start(num, section, title):
        text(left,46,"CAA WRITER    /    REDAZIONE     +     "+section,10,True,sea)
        line(60)
        text(left,100,title,24,True)
        line(787)
        text(left,805,"L10    /    Uso interno    /    Nessun dato personale",9,False,grey)
        text(w-left-42,805,f"{num:02d} / 13",9,True,grey)

    start(1,"PROVE ASSISTITE","Dieci materiali da provare")
    text(left,135,"Quaderno per chi accompagna la prova",15,True,sea)
    text(left,161,"Usa una scheda per compito e per sessione. Le pagine 2-11 affiancano il materiale iniziale e la proposta. Le ultime due servono a verificare la stampa e il ritaglio.",13)
    for i,(title,body) in enumerate([
        ("Concordate come fermarvi","Spiega la prova nella modalità di comunicazione abituale. Chiedi se la persona vuole partecipare. Concordate un segnale per la pausa e uno per terminare. Fermatevi quando lo desidera."),
        ("Scegliete il compito","Apri le copie di prova, separate dalla libreria attiva. Proponi un compito alla volta. Se un passaggio manca nella versione iniziale, segna «non disponibile»."),
        ("Alternate l’ordine","Mantieni lo stesso accesso per entrambe le versioni. Alterna la versione di partenza tra le sessioni. Annota gli aiuti richiesti e i passaggi in cui la persona perde il filo."),
        ("Registrate le difficoltà","Interrompi in caso di attivazione involontaria, disorientamento o barriera critica. Descrivi il passaggio da ripetere. Torna alla versione precedente se necessario."),
    ]):
        y = 247+111*i
        text(left,y,f"0{i+1}",15,True,sea)
        text(left+38,y,title,14,True)
        assert text(left+38,y+24,body,11.5,limit=width-38) < y+110
    line(693)
    text(left,719,"Per la stampa",13,True,sea)
    text(left,742,"Stampa le pagine 12 e 13 su fogli separati, in bianco e nero. Usa A4 al 100%, con orientamento automatico e senza adattamento.",11.5)
    c.showPage()

    for n,d in enumerate(cards,1):
        start(n+1,f"SCHEDA {n:02d}",d["title"])
        text(left,126,f'{len(d["pages"])} pagine   /   Impronta della proposta   {d["sha256"][:12]}',10,False,grey)
        text(left,164,"Compito",13,True,sea)
        assert text(left,187,TASKS[d["id"]],13)<240
        text(left,250,"Cosa osservare",13,True,sea)
        assert text(left,272,d["check"],11.5)<334
        line(338)
        text(left,364,"Tornata  ______      Ruolo  __________________      Accesso  __________________")
        text(left,394,"Pagina  ______       Versione provata per prima  ___________________________")
        for j,label in enumerate(["Indicatore","Prima","Proposta"]):
            text(left+[0,198,350][j],435,label,12,True,sea)
        for j,label in enumerate(["Esito del compito","Tempo in secondi","Comandi / aiuti","Ritorni errati","Attivazioni involontarie"]):
            y=466+30*j
            text(left,y,label)
            line(y+6)
        text(left,615,"Esiti possibili: concluso, con aiuto, interrotto, bloccato o non disponibile.",10,False,grey)
        text(left,651,"Passaggio da rivedere e osservazioni della persona",12,True,sea)
        for y in [688,721,754]:
            line(y)
        c.showPage()

    start(12,"CONTROLLO SU CARTA","Verifica della scala")
    text(left,140,"Stampa su A4 verticale, al 100%. Misura tra le tacche esterne con un righello. Se la scala non coincide, verifica le impostazioni prima del ritaglio.",12)
    text(left,219,"Riferimento orizzontale di 100 mm",13,True,sea)
    line(254,left,100*mm)
    for i in range(11):
        x=left+10*mm*i
        c.line(x,h-254,x,h-254+(16 if i in (0,10) else 9))
        text(x-3,273,str(10*i),9)
    text(left,308,"Lunghezza rilevata  ______________  mm")
    text(left,360,"Quadrato di 18 × 18 mm",13,True,sea)
    c.rect(left,h-439,18*mm,18*mm)
    text(left+85,402,"Larghezza  __________  mm")
    text(left+85,433,"Altezza        __________  mm")
    text(left,493,"Gettoni sul foglio successivo",13,True,sea)
    text(left,516,"Usa A4 orizzontale. Misura ciascun contorno tratteggiato prima di ritagliare. Verifica leggibilità, spazio per le forbici e posizione dei gettoni sulla tavola.")
    for j,title in enumerate(["Gettone","Larghezza (mm)","Altezza (mm)","Esito del ritaglio"]):
        text(left+[0,96,226,344][j],584,title,11,True)
    for j in range(5):
        text(left,617+32*j,str(j+1))
        line(623+32*j)
    c.showPage()
    c.save()

    tokens=next(d for d in cards if d["id"]=="velcro_token_board")
    target=folder/"Prove.pdf"
    with pymupdf.open(stream=stream.getvalue(),filetype="pdf") as out, pymupdf.open(folder/tokens["name"]/"Proposta.pdf") as src:
        assert len(src)==1 and src[0].rect.width>src[0].rect.height
        out.insert_pdf(src)
        out.set_metadata({"title":"CAA Writer | Prove assistite e controllo della stampa"})
        out.set_toc([[1,"Guida",1]]+[[1,d["title"],i+2] for i,d in enumerate(cards)]+[[1,"Scala",12],[1,"Gettoni",13]])
        with pymupdf.open(stream=out.tobytes(deflate=True),filetype="pdf") as check:
            assert len(check)==13 and check[-1].rect==src[0].rect
            assert check[-1].get_pixmap().digest==src[0].get_pixmap().digest
            for page in check:
                assert all(page.rect.contains(pymupdf.Rect(block[:4])) for block in page.get_text("blocks"))
            target.write_bytes(check.tobytes())
    print(target)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder",type=Path)
    build(parser.parse_args().folder)
