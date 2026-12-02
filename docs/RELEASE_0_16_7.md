# CAA Writer 0.16.7 — versione web con pittogrammi ARASAAC

Data: 28 novembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**
(seconda copia automatica: <https://maestrolivio.github.io/caa-writer/>)

## Modifiche

- **Versione web (PWA)**: `npm run build:web` produce un pacchetto statico che
  si apre nel browser senza il motore nativo. La release include
  `CAA-Writer_0.16.7_web.zip`, da pubblicare su un host statico con HTTPS
  (necessario per il service worker e per la cache offline).
- **Solo funzioni reali nel browser**: scrittura, formattazione, impaginazione
  del foglio, «TUTTO MAIUSCOLE», stampa tramite la finestra del browser,
  lettura vocale di sistema e ricerca dei pittogrammi ARASAAC. Le funzioni del
  motore Rust restano visibili ma disabilitate con la spiegazione, non
  simulate.
- **Pittogrammi ARASAAC online**: simbolizzazione automatica tramite la API
  pubblica, immagini da `static.arasaac.org`, cache locale delle ricerche e
  credito Sergio Palao / Governo di Aragona / CC BY-NC-SA 4.0 nell'interfaccia.
- **Scelta manuale del pittogramma**: scheda Inserisci → «Cerca pittogramma»;
  la scelta resta dopo la rianalisi e dopo il ricaricamento.
- **«TUTTO MAIUSCOLE» in tutta l'interfaccia**, non solo nel documento; il
  testo salvato non viene riscritto e la copia `.txt` esce in maiuscolo.
- **Zoom bloccato**: viewport senza ridimensionamento, `touch-action` e
  soppressione dei gesti; la scala è gestita dall'app.
- **Offline corretto**: il service worker mette in cache gli asset con hash
  alla prima visita e ignora `Vary` in ricerca, così la riapertura senza rete
  funziona anche sugli host che aggiungono `Vary: Origin`.
- **APK Android firmato** con la chiave di release permanente (schemi v2 e v3,
  allineamento a 16 KiB). Sui dischi exFAT la build eliminava i file
  AppleDouble `._*` che R8 scambiava per classi; la pulizia ora è compatibile
  con la cache di configurazione di Gradle.

## Verifiche eseguite

- `npm run check`: 0 errori.
- `npm run build` e `npm run build:web`: completati.
- Diagnostica reale della build di produzione con Chromium e WebKit (motore di
  Safari), non con l'anteprima di sviluppo:
  - testo digitato «Maria mangia la mela. Il gatto dorme sul divano.» → unità
    CAA con pittogrammi ARASAAC reali (id 2349, 2462, 2406, 2369, 2571),
    immagini scaricate con risposta 200 `image/png`; «Maria» senza pittogramma,
    come previsto per i nomi propri;
  - ricerca «Cerca pittogramma»: 12 risultati con miniature, scelta applicata,
    conservata dopo un nuovo tasto e dopo il ricaricamento;
  - «TUTTO MAIUSCOLE» attivato dal pannello Controlli: nessun elemento con
    testo e `text-transform` diverso da `uppercase` (0 casi su tutta la
    pagina);
  - impaginazione a 1024×768, 768×1024 e 390×844 senza scorrimento
    orizzontale e senza elementi oltre il bordo;
  - offline con server spento: la PWA si riapre con la schermata iniziale e la
    bozza.

## Limiti dichiarati

- I pittogrammi ARASAAC richiedono la rete: offline il testo resta completo ma
  i disegni possono mancare (il service worker non li mette in cache).
- Safari su iPad reale non è stato provato: la verifica usa WebKit, lo stesso
  motore del browser.
- L'uscita audio della sintesi non è stata ascoltata: è verificata la chiamata
  reale alla API del browser.
- L'aspetto della stampa non è stato ispezionato su carta.
