# Flussi di lavoro reali

Tutti gli esempi presuppongono:

```bash
export CAA_DATA=/tmp/caa-writer-data
export CAA_RES=/percorso/assoluto/risorse   # cartella con dictionaries/it-core.json
BIN=src-tauri/target/debug/caa-cli
```

Il primo avvio importa il lessico e il pacchetto core: può richiedere qualche
secondo. Le operazioni online richiedono rete e non sono necessarie per aprire,
salvare o stampare.

## 1. Ispezione iniziale

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" info
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" status
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" capabilities --format markdown
```

## 2. Creare un progetto e salvarlo

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  project create --path "esercizi/cane.caadoc" --title "Il cane" --kind document

$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  project validate esercizi/cane.caadoc

$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  project export esercizi/cane.caadoc --format pdf
```

La destinazione predefinita dell'export è `exports/<nome>.<formato>` dentro la
radice progetti. Per scegliere un altro percorso relativo usa `--out`.

## 3. Simbolizzare e controllare i buchi

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  call symbolize '{"text":"Il gatto dorme sul divano."}'

$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  call content.validate '{"text":"Il gatto dorme sul divano."}'
```

`content.validate` restituisce `missing` con parola e strategia. Non riempire i
buchi con simboli arbitrari: usa `search`/`affinities` e, se serve la rete,
`online.search`; dichiara i warning.

## 4. Aggiungere e modificare elementi

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  call element.add '{
    "path":"esercizi/cane.caadoc",
    "page":"page-1",
    "element":{"id":"e1","kind":"text","text":"Ciao","x_mm":10,"y_mm":10,"w_mm":40,"h_mm":12}
  }'

$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" \
  call element.update '{
    "path":"esercizi/cane.caadoc","page":"page-1","id":"e1","patch":{"text":"Ciao mondo"}
  }'

# Distruttivo: richiede accesso admin e conferma esplicita.
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" --access admin \
  call element.delete '{"path":"esercizi/cane.caadoc","page":"page-1","id":"e1","confirm":true}'
```

## 5. Modifiche in transazione

`document.update` applica `DocumentCommand` tipizzati e salva in modo atomico:

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" call document.update '{
  "path":"esercizi/cane.caadoc",
  "commands":[
    {"op":"set_text","page":"page-1","id":"e1","text":"Nuovo testo"},
    {"op":"add_page","title":"Pagina 2","layout":"flow"}
  ]
}'
```

Con `out` diverso da `path` non tocchi l'originale.

## 6. Generare un materiale

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" call content.generate '{
  "kind":"material",
  "prompt":"agenda visiva della giornata a scuola",
  "out":"/tmp/agenda.caadoc"
}'
```

`kind` può essere `material`, `story` (richiede `spec`), `layout` (richiede
`spec`) o `image` (richiede prompt e motore immagini configurato). Se il motore
manca, il comando restituisce l'errore reale: non simulare l'immagine.

## 7. Job lunghi

I job vivono **nel processo che li avvia**. Usa `caa-cli rpc` o il server MCP;
una singola invocazione `caa-cli call job.start ...` termina subito e il job non
sopravvive alla chiusura del processo.

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" rpc
```

```json
{"id":1,"method":"job.start","params":{"method":"library.validate","params":{"max_issues":20}}}
{"id":2,"method":"job.status","params":{"id":"job-..."}}
{"id":3,"method":"job.result","params":{"id":"job-..."}}
{"id":4,"method":"job.cancel","params":{"id":"job-..."}}
```

Il job apre una propria istanza del motore sugli stessi percorsi. Evita di
lanciare job che scrivono sugli stessi file contemporaneamente alla GUI.

## 8. RPC JSONL

```bash
$BIN --data-dir "$CAA_DATA" --resources "$CAA_RES" rpc
```

```json
{"id":1,"method":"app.status","params":{}}
{"id":2,"method":"project.list","params":{}}
{"id":3,"method":"symbolize","params":{"text":"Il cane corre."},"access":"read"}
{"id":4,"method":"project.create","params":{"path":"dry.caadoc","title":"Dry"},"dry_run":true}
```

Ogni riga produce una risposta `{"id":...,"ok":true|false,...}`. Il campo
`access` e `dry_run` della singola richiesta sovrascrivono i flag globali.

## 9. MCP

Configurazione tipica di un client MCP:

```json
{
  "mcpServers": {
    "caa-writer": {
      "command": "/percorso/assoluto/src-tauri/target/debug/caa-mcp",
      "args": [
        "--data-dir", "/percorso/dati",
        "--resources", "/percorso/risorse",
        "--access", "write"
      ]
    }
  }
}
```

Sequenza:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"caa://capabilities"}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"app_get_status","arguments":{}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"project_list","arguments":{}}}
```

`tools/call` restituisce `content` con testo JSON e `structuredContent` con lo
stesso oggetto. `isError: true` indica un errore applicativo reale.

## 10. Aggiornare la libreria un pacchetto alla volta

La libreria è fatta di pacchetti con versione propria. Non serve reinstallare
l'app e non esiste un «aggiorna tutto» che riscriva la libreria intera: si
aggiornano solo i pacchetti che risultano indietro.

```bash
# 1. stato reale, offline
caa-cli --data-dir "$DATA" --resources "$RES" call library.packages.status '{}'

# 2. confronto con il repository (se la rete manca arriva un avviso, non un errore)
caa-cli --data-dir "$DATA" --resources "$RES" call library.packages.status '{"check_remote":true}'

# 3. scheda didattica del pacchetto: obiettivi, pubblico, sottocategorie, documenti
caa-cli --data-dir "$DATA" --resources "$RES" call library.package.outline '{"id":"comportamentali"}'

# 4. aggiornamento di un singolo pacchetto dalla copia inclusa (offline)
caa-cli --data-dir "$DATA" --resources "$RES" call library.update_package '{"id":"comportamentali","source":"inclusa","confirm":true}'

# 5. tutti i pacchetti indietro, con fallback offline automatico
caa-cli --data-dir "$DATA" --resources "$RES" call library.packages.update_all '{"source":"auto"}'

# 6. verifica: lo stato dice aggiornato e i documenti si aprono dalla copia utente
caa-cli --data-dir "$DATA" --resources "$RES" call library.packages.status '{}'
caa-cli --data-dir "$DATA" --resources "$RES" library search --category comportamentali --query token
```

Da MCP:

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"library_packages_status","arguments":{"check_remote":false}}}
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"library_package_outline","arguments":{"id":"aac"}}}
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"library_update_package","arguments":{"id":"aac","source":"inclusa","confirm":true}}}
```

Note operative:

- `confirm: true` serve quando il pacchetto è già installato in una versione
  diversa: chiedilo all'utente, non impostarlo per abitudine.
- `library.packages.update_all` accetta `confirm` una volta sola per tutti i
  pacchetti da sostituire: dichiara quanti sono prima di eseguirlo.
- Se `check_remote` è vero e la rete manca, lo stato resta valido e
  `warnings` spiega che il repository non è stato letto.

## 11. Editor universale e libreria

Identifica la destinazione. Per una copia personale usa i progetti e il flusso 5.
Per installare aggiornamenti usa il flusso 10. Per la redazione degli originali
usa il motore dell'Editor universale. Verifica la presenza dei due metodi
`design_*` nei binari effettivi. Le release disabilitano la libreria dev.

Esempio dalla radice di un checkout con binari di debug compilati. Il comando
di copia prepara solo l'ambiente di prova. Tieni separati dati e risorse.

```bash
WORK=$(mktemp -d)
cp -R resources "$WORK/resources"
editor_caa() {
  ./src-tauri/target/debug/caa-cli --dev-library --data-dir "$WORK/data" \
    --resources "$WORK/resources" --access read call "$@"
}
editor_caa app.capabilities '{}'
editor_caa app.status '{}'
editor_caa dev.library.packages '{}'
editor_caa dev.library.open '{"path":"library/boards/boards.agenda-tempo.caadoc"}'
editor_caa dev.library.design_preview '{"path":"library/boards/boards.agenda-tempo.caadoc","page":"home","ids":["c1","c2"],"style":{"background":"#ffdd88"}}'
```

1. Ricava percorso, ID pagina e ID elemento dall'apertura. I valori qui sopra
   sono un esempio. Controlla gli elementi bloccati, la funzione del colore,
   le scelte manuali, i simboli e le azioni. Una pagina per volta, 1–500 ID
   distinti. Le celle interne richiedono l'editor grafico.
2. `dev_library_design_preview` in MCP e `dev.library.design_preview` in CLI
   ricevono gli stessi quattro campi. In `style` indica solo i valori da cambiare.
   Colori #RRGGBB o transparent per background, color, border_color. Intervallo
   0–20 per border_width, border_radius e padding_mm, 1–40 per font_size.
   Usa booleani per bold, italic e underline. Verifica leggibilità e ingombri.
   Con API 1.1 è ammesso anche border_style (solid, dashed, dotted o stringa
   vuota per lo stile predefinito). Verifica lo schema live della versione attiva.
3. Confronta before_svg e svg. In commands verifica i set_style effettivi.
   Mostra le coppie before/after in changes, l'SVG della pagina e i limiti della
   prova. Se changes è vuoto, fermati. Il flag dry_run controlla la richiesta
   di scrittura senza produrre l'anteprima.
4. Solo con conferma esplicita sul risultato passa ad admin sulla stessa copia.
   Invia a `dev.library.design_apply` o `dev_library_design_apply` gli stessi campi,
   la stringa `revision` ricevuta e `confirm: true`. Se la revisione è scaduta
   ricomincia dall'apertura. Non riprovare automaticamente. Non usare l'app
   installata come cartella di lavoro e non inviare la proposta a servizi remoti.
5. Verifica saved, riapri, ripeti l'anteprima (changes vuoto), confronta azioni,
   testi, blocchi, attribuzioni e asset. Controlla la copertina della prima
   pagina e la pagina ritoccata, poi library.validate e la stampa. La grafica
   non incrementa la versione di pacchetto. Controlla la cronologia del §14
   per verificare la generazione attiva e i percorsi modificati.
6. Per modifiche strutturali o di tassonomia che la coppia non supporta,
   usa l'Editor universale dove disponibile. Se manca il comando, sospendi
   quella modifica e proponi l'estensione. Non usare generatori esterni,
   dev.library.save/replace o scritture del manifest come scorciatoie.

Test ripetibile dal repository con copie temporanee e server stdio dedicato
`python3 agent-skill/tests/check_design.py src-tauri/target/debug`.

### Controprova di stile con API 1.1

Su copie usa il caso c1 e c2 dell’esempio. Nel pannello «Estendi colori e bordi»
scegli un altro simbolo della pagina come sorgente, premi «Nessuno», seleziona
c1 e c2, scegli «Solo sfondo» e imposta #ffdd88. Confronta Prima e Dopo.
La conferma modifica il documento in memoria. Salva solo dopo aver verificato
il risultato. Per il file già salvato usa Cronologia.

Una prova negativa con `"ids":["c1","missing"]` deve rifiutare l’intera
richiesta. Un ID bloccato come c3 nella prova automatica resta disabilitato
in GUI. Se è incluso esplicitamente, CLI e MCP rifiutano il lotto. Dopo un
salvataggio, ripetere l’applicazione con la vecchia revisione deve fallire.
Non aggiornare automaticamente il token. Riapri e ripeti il confronto.

Su macOS, dopo la build dei due binari debug, esegui
`cargo test --manifest-path src-tauri/Cargo.toml --lib design_three_clients -- --ignored`.
La prova usa i comandi Tauri del pannello e due processi esterni su copie temporanee.

## 12. Verifica degli originali

Prima di una proposta editoriale verifica che lo schema di library.validate
(tool MCP library_validate) esponga bundled. Se manca, seleziona la build del
checkout. Esegui in lettura su copie dei dati come al punto 11.

```bash
editor_prova_esempio() {
  ./src-tauri/target/debug/caa-cli --no-bridge --access read \
    --resources "$WORK/resources" --data-dir "$WORK/data" call library.validate "$1"
}
editor_prova_esempio '{"bundled":true,"max_issues":0}'
editor_prova_esempio '{"bundled":true}'
```

Con bundled attivo controlli i documenti inclusi, senza sovrapporre gli
aggiornamenti del profilo. max_issues tronca solo i dettagli. Confronta
issues_total, affected_pages, affected_positions e by_code. Raggruppa per
document_id, page_id, element_id e cell_id. Se un campo è null, non indovinarlo
dal testo del messaggio. only_pilots seleziona i 12 ID storici con prefisso
pilota_, diversi dai dieci casi di progetto del piano. In modalità sviluppatore
usa Verifica originali → Solo documenti da verificare → Vedi segnalazioni
raggruppate → Apri nel punto indicato. Ripeti il controllo dopo ogni modifica.

Dalla radice del repository controlla la base iniziale con
`python3 scripts/check_library_baseline.py`. Per confrontare due revisioni
su una copia stabile, conserva il primo output fuori dalla libreria.

```bash
python3 scripts/check_library_baseline.py --resources "$WORK/resources" --snapshot > "$WORK/prima-base.json"
python3 scripts/check_library_baseline.py --resources "$WORK/resources" --compare "$WORK/prima-base.json"
```

Un confronto diverso produce codice di uscita 1. Esamina ogni ID variato.
Non modificare la base o rimuovere i controlli per far passare il confronto.
I crediti incompleti richiedono revisione prima di distribuire i materiali.

## 13. Revisione dei materiali

Usa il motore locale di debug con `--dev-library`, risorse di prova e profilo isolato.
Verifica le capacità effettive prima di agire. Le operazioni dirette
`dev.library.save`, `replace`, `add` e `delete` sono state ritirate dal registro.

1. Esegui i controlli del §12 e apri il materiale. Per un ritirato consulta
   `dev.library.retired` (MCP `dev_library_retired`). Conserva una copia precedente
   del lotto. Per lo stile con confronto puntuale resta preferibile il §11.
2. Invia in lettura a `dev.library.propose` (MCP `dev_library_propose`) un solo
   oggetto `change`. Esempio su una copia di prova.

```json
{"change":{"op":"edit","path":"library/boards/boards.agenda-tempo.caadoc","commands":[{"op":"set_style","page":"home","id":"c1","style":{"background":"#FFDD88"}}]}}
```

| op | Altri campi in change |
|---|---|
| edit | path di catalogo e commands, da 1 a 500 comandi dell’Editor universale |
| add | source locale .caadoc, folder boards o templates, category_id esistente, subcategory_id, eventuali category_name e subcategory_name |
| replace | path e source locale .caadoc. Conserva l’ID di destinazione. Si arresta con elementi bloccati |
| retire | path attivo. Controlla rimandi da elementi e celle. Conserva file e anteprima |
| restore | path ritirato. Riattiva la voce in fondo all’elenco se ID e percorso sono liberi |

3. Esamina tutte le page_svgs come immagini, gli avvisi, il titolo precedente,
   la destinazione e le differenze attese. Mostra l’effetto all’utente. Verifica
   le attribuzioni con evidenze documentali. Un nome o un hash da solo non basta.
4. Solo con approvazione e accesso admin, invia a `dev.library.commit`
   (MCP `dev_library_commit`) il medesimo change con revision e confirm=true
   allo stesso livello di change. Una revisione scaduta richiede una nuova lettura.
   Se il blocco .editor.lock è presente, verifica se esiste un’operazione in corso.
   Non eliminarlo automaticamente.
5. Ricontrolla il catalogo attivo, i ritirati, il contenuto riaperto e la validazione.
   In caso di errore verifica separatamente documento, catalogo e anteprima.
   Ferma il lotto e controlla la revisione attiva prima di qualsiasi nuovo invio.
   Evita di pubblicare una generazione priva di prove di ripristino e diritti.


## 14. Lotti e cronologia della libreria

Verifica che app.capabilities esponga dev.library.history e dev.library.rollback.
Usa un ambiente debug dedicato su macOS o Linux, una cartella di risorse locale
e il motore dell’Editor universale. Gli installer ordinari non abilitano la redazione.

1. Leggi `dev.library.history` (MCP `dev_library_history`) con `{}`. Conserva
   revision e la lista entries, dalla più recente. Prima del primo salvataggio
   revision è null. Registra le differenze attese per ogni pagina.
2. Invia a dev.library.propose una change con op batch ed edits, da 1 a 50
   operazioni edit su percorsi distinti. Ogni edit usa i comandi del §13.
   Esempio minimo su una copia di prova.

```json
{"change":{"op":"batch","edits":[{"op":"edit","path":"library/boards/boards.agenda-tempo.caadoc","commands":[{"op":"set_style","page":"home","id":"c1","style":{"background":"#FFDD88"}}]}]}}
```

3. Esamina items, pagine e avvisi per ciascun materiale. Solo dopo approvazione
   invia a dev.library.commit la stessa change, la revision della proposta
   e confirm=true con accesso admin. Una modifica concorrente richiede una
   nuova anteprima. Confronta generation con la testa della cronologia, riapri
   ogni materiale, verifica i collegamenti, le preferenze, i crediti e le anteprime.
4. Per annullare, rileggi history. Mostra all’utente le operazioni dalla più
   recente fino alla voce scelta inclusa, con tutti i percorsi. Richiedi
   l’approvazione dell’intero insieme. Invia a `dev.library.rollback`
   (MCP `dev_library_rollback`) revision della cronologia, target uguale
   all’id della voce scelta e confirm=true con accesso admin. Per annullare
   solo l’ultima modifica usa lo stesso identificativo per revision e target.
   Il ripristino crea una nuova voce a sua volta annullabile.
5. Se il processo si interrompe, riapri history e verifica il contenuto attivo.
   Una cartella di preparazione rimasta fuori dalla catena non è una revisione
   pubblicata. Non cancellare o spostare .editor-history, .editor-generation
   o un vecchio .editor.lock. In caso di errore sul registro, mancanza di
   spazio o modifiche esterne, ferma il lotto e riferisci il problema.
   Ogni revisione conserva l’intera libreria e può richiedere spazio aggiuntivo.

## 15. Pacchetto in bozza v3

Usa la build debug con API 1.2, `--dev-library` e una copia isolata come nel §11.
Controlla i percorsi effettivi. Le operazioni chiamano il servizio dell’Editor
universale. In GUI apri Libreria DEV e scegli Modifica pacchetto. Il catalogo
ordinario continua a leggere v2. La bozza resta privata e non è distribuibile.

Per leggere usa `dev.library.propose` o `dev_library_propose` con questi argomenti.

```json
{"change":{"op":"package","package_id":"aac","command":{"op":"inspect","document_id":"boards.agenda-tempo"}}}
```

Leggi `order` per gli ID attivi e `pages` per le pagine del documento.
`package.order` conserva anche le posizioni dei ritirati. Per la verifica
dell’intera libreria sostituisci command con `{"op":"audit"}`. Controlla in
audit l’indice, le impronte, le anteprime e unresolved. ID duplicati, orfani
o file illeggibili interrompono la richiesta. Inspect e audit sono di sola lettura.

Per modificare, sostituisci solo command con uno degli oggetti seguenti.
I nomi indicano gli argomenti effettivi del servizio.

| op | Altri campi e significato |
|---|---|
| set_package_info | name e description del pacchetto |
| reorder_path | order con tutti gli ID attivi del pacchetto una sola volta, nell’ordine desiderato |
| set_path | path_id e path con label e documents, lista ordinata di ID anche esterni |
| set_membership | document_id e destination, ID del nuovo proprietario. Il documento va in fondo. Scollega prima variante e copertina |
| link_variant | document_id e variant con family_id, support, local_exception facoltativa e related facoltativo, lista di ID |
| set_cover_page | cover con document_id e page_id ricavati da inspect |
| set_attribution | attribution con author, source (URL dell’opera), license e constraints testuali. Non dedurre diritti dalla sola presenza di un URL |
| set_alias | alias nuovo e document_id attivo locale. Vietate catene e collisioni |
| set_dependency | dependency con ID pacchetto e min_version numerica con punti. Dipendenze obbligatorie senza cicli |

Per rimuovere un percorso, una variante, una copertina, un alias o una dipendenza
passa esplicitamente null nel rispettivo campo path, variant, cover, document_id
o min_version. Per ritiro e ripristino usa retire e restore del §13. Risolvi i
collegamenti in ingresso senza cancellarli automaticamente.

Esempio da proporre su una copia di prova con i due ID attivi.

```json
{"change":{"op":"package","package_id":"aac","command":{"op":"set_path","path_id":"routine","path":{"label":"Routine quotidiana","documents":["boards.agenda-tempo","boards.alimentazione"]}}}}
```

Confronta before e package, eventuali affected, aliases, cover_svg e blockers.
Mostra i titoli nell’ordine risultante e le conseguenze per gli altri pacchetti.
Dopo approvazione umana usa `dev.library.commit` o `dev_library_commit` in admin
con lo stesso change, revision della proposta e confirm true. Controlla saved,
riapri inspect e history. Con revision scaduta riparti dalla lettura.
Per tornare indietro segui il §14. Le eccezioni locali sono annotazioni editoriali.
Il comando non applica stili ai documenti. Le attribuzioni del pacchetto non
sostituiscono le evidenze sui singoli asset.

## 16. Ricerca e confronto per attività

Con API 1.3, `library.search` e `library_search` accettano lo stesso oggetto
piatto. Il testo in query è una stringa. Per confrontare le proposte di una
famiglia parti dalla ricerca in lettura.

```bash
caa-cli --access read call library.search '{"query":"preparare lo zaino","printable":true,"limit":4}'
caa-cli --access read library search --family-id agende:preparare-lo-zaino --printable
caa-cli --access read call library.search '{"family_id":"agende:preparare-lo-zaino","support":"checklist"}'
```

Per MCP invia al tool library_search lo stesso JSON dei comandi call.
Leggi activity.family_id dai risultati reali. Confronta esattamente quell’ID,
senza dedurlo dall’ordine di ricerca. Se manca, conserva il materiale singolo.
I campi activity.support e activity.label descrivono il materiale. Non dedurre
l’autonomia della persona. Le coppie riconosciute dai titoli v2 sono proposte
di consultazione. Le voci di activity.related sono suggerimenti tematici,
da distinguere dalle varianti. In modalità DEV, activity.editorial segnala
che la bozza ha fornito metadati. I percorsi di activity.paths sono cercabili
per nome. L’installazione ordinaria non legge le bozze private.

Confronta l’anteprima effettiva, l’obiettivo, il numero di pagine, i simboli
mancanti e la stampabilità. L’anteprima è un derivato. Non modificarla a mano.
In GUI usa Apri scheda, Confronta ed Esplora il pacchetto. Personalizza una
copia assegna un nuovo ID in memoria. Il file viene scritto solo al salvataggio.
Le mie copie mostra le copie riconosciute nei recenti del profilo.

## 17. Aspetto e guida

In Redazione L07 scegli un elemento visibile e sbloccato. Leggi pagina,
ID, celle, azioni, metadata e stile. Conserva le preferenze manuali.
Per un originale passa sempre da dev.library.propose con --dev-library
e risorse di sviluppo. Esempio di parametri su una copia di prova

```json
{"change":{"op":"edit","path":"library/boards/boards.agenda-tempo.caadoc","commands":[
  {"op":"apply_component","page":"home","id":"c2","preset":"step"},
  {"op":"set_reading_order","page":"home","id":"c2","order":1},
  {"op":"set_guide_step","page":"home","id":"c2","step":"Scegli una carta"},
  {"op":"set_cut_zone","page":"home","id":"c2","enabled":true}
]}}
```

I preset heading, card, step, pair, token, contrast e print applicano colori
e bordi concreti con metadata.component.id e revision 1. Non inseriscono
simboli o azioni. Per più elementi specifica un comando per ogni ID dopo
aver escluso i blocchi. Verifica gli SVG e i dati modificati anche quando
l’anteprima è identica. Una guida vuota, ordine 0 o enabled false eliminano
la rispettiva annotazione. Ordine crescente, poi automatico. L’ordine vale
anche per il lettore. set_cut_zone aggiunge il tratteggio di 0,3 mm
nell’SVG e nel PDF. Verifica lo spazio per le forbici, gli eventuali
avvisi di sovrapposizione e la fascia di sicurezza di 8 mm.

### Inserisci componente

Sulla pagina di disegno scelta misura lo spazio libero e verifica i margini.
Questi comandi creano una coppia di celle modificabili in una pagina nuova
e aggiornano soltanto la pronuncia della seconda. Usa ID liberi.

```json
[
  {"op":"add_page","id":"lab","title":"Componenti","layout":"absolute"},
  {"op":"insert_component","page":"lab","id":"fruit","preset":"pair","text":"Mela","second":"Pera","x_mm":25,"y_mm":30},
  {"op":"update_grid_cell","page":"lab","id":"fruit","cell_id":"fruit-c2","spoken_text":"La pera"}
]
```

Metti l’elenco in change.commands per edit. Le coordinate sono fisse
anche su pagine flow e grid. Le pagine di testo libero sono escluse.
Modelli in mm e comportamento iniziale

| preset | base × altezza | comportamento |
| --- | --- | --- |
| heading | 120 × 18 | lettura del titolo |
| card | 48 × 48 | aggiunta alla frase, symbol_from facoltativo per riusare un simbolo incorporato sulla pagina |
| step | 80 × 22 | selezione del passo |
| pair | 100 × 42 | due celle vocali, second obbligatorio, nessuna correzione automatica |
| token | 28 × 28 | selezione del gettone |

Confronta le pagine e controlla le etichette lunghe. Nella GUI il confronto
blocca la conferma se manca un rettangolo visibile o una coordinata o misura
differisce di oltre 0,5 mm fra modello locale e rendering Rust. Questa
verifica non misura la stampante. Su CLI/MCP controlla gli SVG della proposta
e le avvertenze. Se una posizione è occupata, proponi alternative senza
spostare il materiale esistente.

Per una griglia usa ad esempio
`{"op":"update_grid_cell","page":"home","id":"grid-1","cell_id":"c1","spoken_text":"Apri"}`.
Sostituisci sempre gli ID con quelli letti. text e spoken_text sono
indipendenti. Per frasi simbolizzate verifica anche i token nel relativo
editor. Non forzare riduzioni respinte con la sostituzione di cells.

Verifica Prova utilizzatore, anche senza voce. Controlla etichette, aree
piccole e destinazioni. Le azioni esterne sono disattivate. Solo dopo
approvazione usa dev.library.commit con change identico, revision e
confirm true in admin. Rileggi il risultato e verifica la cronologia.

## 18. Diritti degli allegati

Nella versione di sviluppo L08 apri Modifica pacchetto → Diritti. Attendi
la scansione offline. Il filtro del materiale include anche i documenti
senza allegati. L’attribuzione generale resta separata dalle decisioni per file.

Con la CLI di sviluppo usa le risorse della copia di redazione. Il catalogo
ARASAAC è facoltativo e resta locale. Per la sola lettura usa ad esempio

```sh
src-tauri/target/debug/caa-cli --no-bridge --dev-library --access read \
  --resources "$RISORSE_REDAZIONE" --data-dir "$DATI_DI_PROVA" \
  call dev.library.propose '{"change":{"op":"package","package_id":"aac","command":{"op":"audit_rights","all_packages":true}}}' > "$DATI_DI_PROVA/diritti.json"
python3 scripts/export_rights_review.py "$DATI_DI_PROVA/diritti.json" .local/Diritti-nuova-verifica
```

La cartella dati deve già esistere. Scegli un nome di output libero per i
prospetti. Senza all_packages il risultato riguarda il solo pacchetto.
In MCP passa gli stessi parametri a dev_library_propose. Non inviare il
rapporto completo se basta il riepilogo. La risposta rights include

- catalog per i file confrontati, missing per le voci non disponibili e
  stale per le decisioni senza riscontro corrente. Un catalogo vuoto o
  incompleto impedisce di escludere ulteriori corrispondenze.
- documents e items per i materiali attivi e gli allegati in assets/.
  Le occorrenze sono file di archivio, non singole visualizzazioni.
- exact per un solo riscontro binario senza conflitti rilevati, ambiguous
  per più ID, più nomi o un numero discordante, unmatched in assenza di
  riscontro ARASAAC. Controlla core_hint separatamente. Le URL degli ID
  candidati derivano dal repertorio locale. Nessuna verifica online implicita.
- pending, blocked e documented per lo stato redazionale. Tutti restano
  esclusi dalla distribuzione automatica. Anche i casi univoci richiedono
  riscontro della fonte, dei vincoli e delle modifiche.

Per annotare un blocco usa nel pacchetto proprietario un comando come

```json
{"op":"review_asset","record":{"document_id":"ID_LETTO","asset":"assets/PERCORSO_LETTO","sha256":"IMPRONTA_LETTA","note":"Due candidati da distinguere","evidence":null}}
```

Riprendi i dati dalla stessa riga. Per documentare una fonte sostituisci
null con un oggetto completo con author, holder, source (URL puntuale),
license, license_url, constraints, modifications. Non indovinare i valori.
Per ARASAAC controlla Sergio Palao, titolare, CC BY-NC-SA 4.0, riferimento
puntuale, condizioni e modifiche. Confronta previous_review prima del
salvataggio, anche se si sostituisce una fonte documentata con un blocco.
La proposta riguarda una sola occorrenza. Non propagarla alle copie uguali.
Conferma solo la revisione autorizzata via dev.library.commit in admin.
Rileggi audit_rights dopo il salvataggio. La cronologia consente il ripristino.
Le decisioni restano nella bozza privata v3. Usa L08 o successiva per aprire
bozze con asset_reviews. Le versioni precedenti non riconoscono questo campo.

## 19. Installazione e ripristino nel profilo

Verifica le capacità del binario e il profilo. Opera su una copia di prova
per i collaudi. Per modificare i contenuti usa l’Editor Universale.
La distribuzione richiede la revisione L08 anche se l’installazione riesce.

1. Leggi `library.packages.status` con `check_remote:false`. Se ci sono
   errori di lettura, fermati. Scegli un ID presente e indica la versione.
2. Usa `library.update_package` con sorgente `inclusa` per lavorare offline.
   Controlla `updated`, `copied` e la versione. Per un lotto verifica anche
   `failed` e `warnings`. Ogni pacchetto ha un ripristino separato.
3. Per annullare l’ultima installazione leggi di nuovo lo stato. Se manca
   `rollback`, non ci sono installazioni annullabili. Mostra `rollback.id` e
   `rollback.version`, ossia la versione che uscirà dal catalogo.
4. Solo con autorizzazione, accesso admin e la revisione esatta di quello stato,
   usa `library_packages_rollback` via MCP o il metodo CLI equivalente.

```bash
caa-cli --resources "$RES" --data-dir "$DATA" --access admin --no-bridge call library.packages.rollback '{"revision":"REVISIONE_CONFERMATA","confirm":true}'
```

5. Verifica stato, ricerca e apertura, poi controlla la copia personale.
   In caso di conflitto rileggi lo stato e mostra le differenze prima di riprovare.
   Non recuperare spazio eliminando manualmente cartelle `.release-*`.

## 20. Prove pilota L10

Usa `scripts/pilot_review.py` con il catalogo locale e una destinazione nuova.
Il comando lavora su copie temporanee, propone e applica comandi dell’Editor
Universale e verifica il ripristino degli originali di prova. Tieni i file
prodotti separati dalla libreria attiva. Le copie hanno gli stessi ID.

Per una casella indipendente usa un elemento con `action.type` uguale a
`toggle` e `metadata.checklist` uguale a true. Per risposte alternative
usa `metadata.group` comune alle opzioni. Tieni separati i due comportamenti.
Verifica la stessa sequenza con «Prova utilizzatore» e in anteprima.
Cambia pagina, torna, controlla le scelte, poi prova «Ricomincia» o
«Azzera scelte». Le spunte sono di sessione e non si salvano nel documento.

In `Confronto.html` seleziona materiale e pagina. Registra le osservazioni
reali separando Prima e Proposta. Esporta il JSON prima di chiudere.
Non usare risultati automatici come prove con persone o su carta.
Se emerge una barriera critica interrompi il caso, registra i passi,
correggi la proposta nell’editor e ripeti su copie nuove. Non estendere
ai lotti finché restano blocchi di accessibilità o sui diritti.

## 21. Revisione dei 340 materiali L11

Apri `.local/Lotti-L11/Confronto.html` in locale. Individua titolo,
pacchetto, ID e pagina. Leggi `Lotto.json` per ricostruire i comandi e
`Registro.csv` per verificare le impronte delle due copie. Le revisioni
provengono da ambienti di prova temporanei. Non riutilizzarle per una
conferma su un altro profilo. Le proposte mantengono gli ID originali.

1. Per una verifica apri `Proposta.caadoc` fuori dal catalogo attivo.
   Confronta la stessa pagina con `Prima.caadoc`. L’anteprima SVG mostra la
   disposizione. Per le azioni usa il lettore e la prova dell’editor.
2. Verifica gli avvisi per elemento e cella. In `Pittogrammi.csv` una
   corrispondenza è un candidato. Per «Indietro» distingui la cronologia
   dal ritorno alla prima pagina. Verifica la scelta con chi usa la tavola.
   Non assegnare immagini per semplice somiglianza del testo.
3. Per ulteriori modifiche crea una copia di prova con il percorso
   dell’originale, verifica lo stato con dev.library.open, proponi comandi
   tipizzati nuovi e rivedi le differenze. Segui i §§13–14 per il lotto.
   Le immagini di Riferimenti servono al confronto. Non scrivere direttamente
   su ZIP, manifest, anteprime o risorse della libreria.
4. Registra eventuali problemi grafici, azioni involontarie, modifiche del
   testo parlato e misure sulla carta. Nessuna prova software sostituisce
   una verifica assistita o una decisione sui diritti. Non pubblicare i lotti.

## 22. Edizione completa della libreria

Nella build di sviluppo 0.20.0, dopo l’esame dei singoli lotti, puoi aggregare
le modifiche della stessa base con `dev.library.propose`. Usa `change.op`
uguale a `edition`, `version` numerica puntata superiore a ogni versione
corrente ed `edits` con un solo edit per percorso attivo (massimo 500).
Lavora su una copia integra delle risorse di partenza. Il riepilogo omette
gli SVG già esaminati. Il comando esclude il catalogo con ritiri o requisiti
di pacchetto da rigenerare. Per un sottoinsieme usa batch.

Dopo l’approvazione esplicita usa `dev.library.commit` con la stessa change,
la revision appena ricevuta e confirm true. Controlla la cronologia, riapri
tutti i documenti e confrontali con le proposte. L’operazione aggiorna
il catalogo locale. La pubblicazione esterna richiede una richiesta distinta.
Le proposte L10 e L11 della base 8cb7bd2 sono già applicate nella 0.20.0.
Non ripeterle su questa edizione.
