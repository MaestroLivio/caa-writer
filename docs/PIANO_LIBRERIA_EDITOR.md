# CAA Writer · Piano per la libreria, i pacchetti e l’Editor universale

## Edizione 0.20.0

Le 350 proposte approvate (10 piloti e 340 materiali in 70 lotti) sono
state riapplicate tramite i comandi dell’Editor Universale in una generazione
di sviluppo isolata. I nove pacchetti passano da 2026.11 a 2026.12.29.
I documenti riaperti corrispondono alle proposte, salvo la data di modifica.
I 2.509 allegati, le licenze e le posizioni con avvisi sono rimasti invariati.
Le alternative ARASAAC locali non fanno parte dell’edizione. La verifica
delle attribuzioni e le prove con persone e su carta restano aperte.

Il controllo di integrità e il registro dei documenti ora si riferiscono
alla 0.20.0. Le sezioni seguenti documentano anche la preparazione sulla
base precedente 8cb7bd2. Non ripetere i comandi dei piloti e dei lotti sui
documenti già aggiornati.

## Cronologia di attuazione

**L01 attivo nel checkout.** Gli ID di posizione sono strutturati. I totali restano completi quando si limita l’elenco. Il pannello sviluppatore offre “Verifica originali”, filtro, raggruppamento e apertura nel punto indicato. Il percorso GUI richiede collaudo interattivo. [Procedura di controllo](../agent-skill/references/workflows.md#12-verifica-degli-originali) e [controllo riproducibile](../scripts/check_library_baseline.py). La base è il commit 8cb7bd2. Il confronto di catalogo, documenti, metadati, crediti, asset e anteprime non ha rilevato scarti.

**L02 in corso.** Il pannello sviluppatore e il motore condividono la [revisione editoriale](../agent-skill/references/workflows.md#13-revisione-dei-materiali). CLI e MCP espongono proposta, conferma e archivio. Il ritiro conserva i file, controlla i riferimenti in elementi e celle e aggiorna i conteggi. Il ripristino reinserisce la voce in coda. Verificati su copie aggiunta, sostituzione, modifica, ritiro e ripristino. Serve ancora il collaudo grafico, la matrice di accesso completa e la verifica delle destinazioni indirette su ogni piattaforma.

**L07 attiva in parte in Redazione.** Aspetto e guida offre sette stili,
confronto SVG e conferma. La Prova utilizzatore mostra in memoria l’ordine,
i passi e le indicazioni di ritaglio. Le celle sono modificabili per ID.
Il ridimensionamento considera le fusioni e blocca perdite di contenuti.
Inserisci componente crea cinque strutture a posizione fissa. Prova e lettore
condividono le azioni locali. Il ritaglio compare anche in SVG e PDF.
Il confronto in GUI verifica i rettangoli entro 0,5 mm. Verificato un PDF
campione A4. Restano controllo dei testi, verifica fisica e tecnologie assistive. [Comandi e limiti](../agent-skill/references/workflows.md#17-aspetto-e-guida).

**L06 in sviluppo.** La libreria collega ricerca per attività, scheda con
confronto, pacchetto ed editor. Il filtro Stampabile è trasversale. La ricerca
v2 riconosce le varianti dai suffissi checklist, sequenza verticale, sequenza
lineare e striscia orizzontale. In DEV si aggiungono i dati espliciti della
bozza v3. I titoli correlati suggeriti per argomento richiedono verifica.
Le copie personali create dalla scheda hanno un nuovo ID e conservano
il riferimento all’originale. Le mie copie è limitata ai recenti del profilo.
Verificato il componente a 320, 768 e 1280 pixel con le anteprime reali
dello zaino, dati Tauri simulati e ritorno alla seconda pagina. Restano
il collaudo nativo e assistivo e le prove con persone e stampa.
[Procedura API 1.3](../agent-skill/references/workflows.md#16-ricerca-e-confronto-per-attività).

**L05 attiva in sviluppo.** Apri Libreria DEV → Modifica pacchetto.
La bozza privata v3 conserva proprietà e ordine separati dalla classificazione
v2. Supporta percorsi trasversali, varianti per famiglia, note locali, copertine
generate da pagina e attribuzioni. Alias e dipendenze obbligatorie sono disponibili
tramite CLI e MCP. La verifica in sola lettura genera un indice con impronte
e controlla ID e riferimenti. [Flusso API 1.2](../agent-skill/references/workflows.md#15-pacchetto-in-bozza-v3).
Simulazione della base riuscita su 9 pacchetti e 350 documenti senza duplicati
né orfani. Prove su copie con ripristino integrale dei contenuti. La ricerca
ordinaria, la distribuzione e l’installazione continuano a usare il catalogo v2.
Restano da integrare i metadati didattici completi delle famiglie, l’eredità
degli stili, le dipendenze facoltative e il registro delle fonti degli asset.
La bozza non abilita la distribuzione.

**L04 in collaudo su macOS.** «Estendi colori e bordi» permette di scegliere
le destinazioni, vedere le esclusioni e confrontare Prima e Dopo. La proposta
usa lo stesso motore di CLI e MCP, con schemi di stile API 1.1.
La [prova su tre copie](../src-tauri/src/dev_library/parity.rs) confronta
i comandi Tauri, la CLI e il server MCP stdio su due sfondi, ID inesistente,
blocco, revisione scaduta e annullamento. Pannello verificato anche isolatamente
nel browser. Restano il collaudo integrato della finestra nativa e la verifica
con tecnologie assistive. Gli schemi generali di DocumentCommand restano da estendere.

**L03 attiva in sviluppo su macOS.** Ogni salvataggio prepara una copia completa delle risorse di libreria, controlla la revisione e le impronte e scambia due cartelle sullo stesso volume. La cronologia conserva l’albero precedente. Da Libreria DEV aprire Cronologia, esaminare le operazioni coinvolte e ripristinare. La revisione ripristinata è a sua volta annullabile. CLI e MCP accettano lotti da 1 a 50 edit distinti. Vedi [procedura e limiti](../agent-skill/references/workflows.md#14-lotti-e-cronologia-della-libreria).

Su copie dei dieci piloti, un lotto ha cambiato soltanto i bordi selezionati. Il confronto ha verificato la conservazione dei campi e delle immagini. Il ripristino ha restituito file identici agli originali. Ripetere con `agent-skill/tests/check_generations.py`.

La prova con due processi ha prodotto un unico commit. Verificati sei punti di interruzione, errore simulato di spazio esaurito, blocco e ripristino dopo riavvio. La prova riguarda l’arresto del processo. Mancano ancora prove di perdita di alimentazione, Linux, recupero delle bozze interrotte, limiti di occupazione e politica di conservazione. Il file system deve supportare lo scambio atomico. Sugli altri sistemi, incluso Windows, la redazione di originali è in sola lettura. Non esportare l’archivio privato e non aggiornare la base CI in automatico. Il registro locale non certifica l’autenticità di un lotto di pubblicazione.

**L08 avviata.** [Evidenze per hash](attribuzioni_per_hash.csv) e [riepilogo dei dieci piloti](attribuzioni_piloti.csv) sono riproducibili offline con `python3 scripts/review_library_credits.py --check`. Su 757 gruppi, 697 presentano un numero nel nome, 53 un nome privo di riscontro, 6 nomi multipli per gli stessi byte e uno coincide con Core soltanto dopo aver rimosso gli spazi esterni. Nessun credito è stato confermato. Il quaderno di comunicazione comprende tre gruppi con nomi multipli. Per ogni gruppo verificare la fonte e le modifiche, poi ciascuna occorrenza. Il pannello Diritti ora include le singole occorrenze. I conteggi per nome qui sopra descrivono l’inventario iniziale.

**L08 · confronto locale eseguito.** Nel profilo Redazione il confronto delle 2.509 occorrenze con 13.802 file ARASAAC locali ha restituito 2.366 riscontri univoci, 142 ambiguità e un file Core corrispondente solo ignorando gli spazi esterni. Sui dieci piloti sono ambigue sette occorrenze nel quaderno e una nell’abbinamento. I crediti attendono la verifica delle fonti. La distribuzione rimane sospesa. [Procedura e limiti](../agent-skill/references/workflows.md#18-diritti-degli-allegati).

**L09 locale in verifica.** Installazione selettiva offline e ripristino per profilo disponibili in Redazione, CLI e MCP di sviluppo. Le copie personali conservano ID sorgente e data del documento d’origine. Test ripetibile con `python3 agent-skill/tests/check_installs.py src-tauri/target/debug`. Restano da verificare la distribuzione remota e le piattaforme diverse da macOS. Definire la pulizia delle generazioni inattive.

**L04–L07 in verifica. L10 in collaudo. L11 su copie isolate. L12 da realizzare.** Prima di migrare gli originali verificare ripristino, parità e diritti. Un ritiro editoriale non esclude i file dagli installer. La procedura di pubblicazione dovrà includere soltanto i materiali attivi e autorizzati.

**Decisione proposta** — Conservare i nove pacchetti come unità di distribuzione. Presentare all’utente attività e varianti che possono attraversare più pacchetti. Affidare ogni modifica editoriale a un comando dell’Editor universale, compresa la descrizione di un pacchetto. Il motore genera catalogo, copertine e anteprime.

**Prima consegna** — Su una copia di “Agenda e tempo”, cambiare due stili, vedere gli effetti sulla pagina, annullare, riaprire e confrontare il risultato fra GUI, CLI e MCP. Provare anche un conflitto e un arresto durante il salvataggio. Finché questi passaggi non sono affidabili, gli originali restano fermi.

**Risultato per chi usa il programma** — Cercare “preparare lo zaino”, vedere la differenza tra una sequenza guidata e una lista, stamparne una o adattarne una copia. Un successivo aggiornamento conserva quella copia, i preferiti e le posizioni dei simboli.

Il documento distingue lo **stato rilevato** (§1 e colonna iniziale del §2) dalle **proposte da implementare** (§§3–8). I tempi e le soglie sono obiettivi da validare. Nessuna autorizzazione alla pubblicazione è implicita nel piano.

## 1. Quanto lavoro c’è

Verifica su macOS 27.2.1 arm64, base Git `8cb7bd2`, versione 0.19.2 con modifiche locali precedenti a editor, automazione, skill e guide. La build debug include `src-tauri/src/dev_design.rs`, assente nella release. Dati temporanei separati, accesso in lettura senza bridge, nessun controllo remoto e zero simboli nel database isolato. I documenti possono comunque incorporare asset.

| ID e destinazione iniziale | Materiali | Pagine | Elementi | Documenti segnalati | Pagine segnalate | Posizioni | Avvisi |
|---|---:|---:|---:|---:|---:|---:|---:|
| aac · Comunicare | 76 | 372 | 5.141 | 30 | 234 | 776 | 1.552 |
| schede · Esercitarsi | 70 | 140 | 2.169 | 0 | 0 | 0 | 0 |
| agende · Organizzare la giornata | 61 | 80 | 966 | 3 | 3 | 3 | 6 |
| comportamentali · Scegliere e seguire progressi | 40 | 40 | 538 | 12 | 12 | 19 | 38 |
| teacch · Svolgere attività strutturate | 30 | 31 | 650 | 0 | 0 | 0 | 0 |
| storie-sociali · Prepararsi a una situazione | 25 | 145 | 838 | 0 | 0 | 0 | 0 |
| giochi · Giocare e abbinare | 22 | 97 | 760 | 0 | 0 | 0 | 0 |
| stampabili · Stampare e costruire | 16 | 16 | 316 | 4 | 4 | 4 | 4 |
| storie-caa · Leggere insieme | 10 | 52 | 385 | 0 | 0 | 0 | 0 |
| **Totale** | **350** | **973** | **11.763** | **49** | **253** | **802** | **1.600** |

Le etichette dopo gli ID sono proposte di navigazione. Pagine ed elementi sono conteggi di catalogo. I 320 template e le 30 board hanno prodotto 0 errori e 301 documenti senza segnalazioni in `library.validate`. L’assenza di avvisi lascia aperta la verifica di comprensibilità, uso e stampa.

- [Inventario di 350 documenti](libreria_inventario.csv) con carico per materiale, asset e voci di licenza. [Registro di 802 posizioni](libreria_avvisi.csv) con ID di documento, pagina, elemento ed eventuale cella. Le ultime due colonne sono indicatori 0/1. Una posizione indica dove intervenire, più posizioni possono richiedere lo stesso pittogramma.
- Ho confrontato le regole di `library_quality::check_document` con i documenti aperti in sola lettura. Il report espone l’ID nel messaggio e omette la pagina. Ho ricostruito la pagina dal documento e confrontato le frequenze per documento, ID riportato e codice con tutti gli avvisi CLI. Scarto zero. Le 798 posizioni con entrambi i codici producono 1.596 avvisi. Altre quattro celle hanno solo `pittogramma-assente`, dentro `bubble-3` di `comic_andiamo_parco`, `comic_mi_aiuti`, `comic_ora_di_dormire` e `comic_sono_felice`.
- Il manifest v2 conta 798 mancanze in 45 documenti. Il vecchio `resources/library/report.json` ne riporta 866, senza una riconciliazione verificata con questa revisione. Rigenerare i conteggi dalla stessa scansione, includendo le celle come già previsto da `dev_library::count_missing_symbols`. Distinguere “testo intenzionale”, “da associare” e “associazione da verificare”. Mai inserire un simbolo per abbassare il conteggio.
- In 292 documenti ho contato 2.509 occorrenze di asset incorporati. Tutti i 350 file `licenses.json` hanno zero voci. Verificare anche i crediti presenti altrove. Incrociare [l’inventario delle attribuzioni](INVENTARIO_ATTRIBUZIONI.csv) per impronta e fonte. **Bloccare la distribuzione di ogni variante con attribuzioni irrisolte**, anche se il salvataggio conserva fedelmente una lista vuota.

### Confronto delle interfacce

| Verifica | App installata | Build debug del checkout |
|---|---|---|
| app.capabilities / tools/list | 110 operazioni, 108 tool | 113 operazioni, 111 tool nel registro |
| app.status | 0.19.2, bridge assente nella prova | 0.19.2, bridge assente nella prova |
| library.packages.status e nove library.package.outline | 9 pacchetti 2026.11, offline | Stesse nove schede, descrizione di pacchetto vuota in tutte |
| Redazione | Modalità dev disabilitata nella release | Attivazione esplicita con --dev-library, comandi grafici disponibili |

Per ciascun binario ho confrontato i nomi, il metodo associato, il titolo, le proprietà dello schema di ingresso, i campi obbligatori e gli indicatori di lettura, distruttività e idempotenza. Corrispondenza completa tolto `dry_run` aggiunto da MCP. `methods` e `speak` sono alias CLI. Cambiano fra versioni gli schemi degli array di `document.update`, `content.transform`, `layout.edit`, `import.run`. Il debug aggiunge la coppia grafica. Verificare le capacità a ogni avvio perché il numero versione è identico. Il confronto non certifica gli output di ogni metodo né le autorizzazioni di un server già configurato.

## 2. Dalle capacità attuali alle modifiche richieste

Percorsi abbreviati rispetto a `src/lib/components/` e `src-tauri/src/`. Le coppie con barra riportano metodo CLI e tool MCP. **Nuovo** identifica un contratto da sviluppare. Tutti i comandi nuovi dovranno avere anche un controllo GUI e un test su dati isolati.

| Area ed evidenza attuale | Cambiamento e comandi | Persistenza, alternativa e prova |
|---|---|---|
| `LibraryBrowser.svelte`, runSearch, remember, readStored. Filtri e paginazione, recenti/preferiti in localStorage con limite di 40 voci. Quattro titoli sullo zaino hanno tutti complessità “base”. | Raggruppare per attività. Schede con variante, supporto e azione primaria. Estendere library.search / library_search con family_id e support. Il confronto è una vista, non scrive documenti. | Indice locale derivato e stato di ritorno per profilo. Se manca la famiglia, mostrare il documento singolo. Testare ritorno su pagina 2 con focus, filtri e preferiti invariati. |
| `DeveloperLibrary.svelte`, preview, replace, confirmAdd. `dev_library.rs`, preview e refresh_entry_for_path. Anteprima iniziale e gestione file. | Spostare redazione in “Pacchetto” dentro l’editor. Bozza, differenze per pagina e prova. Oggi dev.library.open / dev_library_open. **Nuovo** BeginDraft con dev.library.draft / dev_library_draft. | Bozza locale separata e revisione base. In release offrire solo la copia personale. Chiudere e riaprire la bozza senza alterare l’originale. |
| `library_packages.rs`, merge, install_entries. La sostituzione usa category_id e scrive i file prima dell’indice. | Separare appartenenza e ricerca. Mostrare aggiunte, modifiche e ritiri. Estendere library.package.outline / library_package_outline e library.update_package / library_update_package. **Nuovo** SetMembership nell’editor. | Manifest vNext e generazioni locali. Lettore v2 mantenuto. Spostare un tag e verificare che un aggiornamento non rimuova materiali da un altro pacchetto. |
| `UniversalEditor.svelte`, apply, snapTo, inspectorSharePalette. `SidePanel.svelte`, buttonThemes. `src/app.css`, .elem-theme. La propagazione attuale interessa i pari visibili e sbloccati della pagina. | Selettore per ruoli con anteprima delle esclusioni. Riutilizzare SetStyle e SetPosition. **Nuovi** SetRole, DistributeSelection e ApplyComponent. document.update / document_update oggi riguarda i progetti. Per gli originali usare la transazione proposta sotto. | Ruoli e override nel documento. Senza tema usare lo stile concreto salvato. Tre elementi, uno bloccato, due modificati, un solo Annulla. |
| `universal.rs`, apply_transaction e render. `commands.rs`, document_apply, document_page_svgs, document_export. `universal_build.rs`, preview_svg. `UniversalEditor.svelte`, localRender. | Vista affiancata tela/stampa con avvisi cliccabili. **Nuovo** InspectPage, dev.library.inspect / dev_library_inspect. Evidenziare il rettangolo interessato e indicare la pagina. | Geometria canonica in mm. SVG e PNG di document_export oggi riguardano la prima pagina. PDF per il fascicolo. Confrontare anche pagina 2, testo lungo, celle unite e link. |
| `dev_design.rs`, run. `automation/mod.rs`, dispatch_with_options. `automation/registry.rs`, input_schema. `bin/caa-cli.rs` e `bin/caa-mcp.rs`. Una pagina, 1–500 elementi, solo stile. | Oggi dev.library.design_preview / dev_library_design_preview e dev.library.design_apply / dev_library_design_apply. **Nuovi** dev.library.propose / dev_library_propose e dev.library.commit / dev_library_commit per contenuto, celle, azioni, ordine e metadati. | Revisione, elenco dei comandi e snapshot. Se la versione non supporta il comando, sospendere quel cambiamento. Stessa proposta GUI/CLI/MCP, stessi ID e differenze. |
| `library_quality.rs`, check_document e validate_manifest. `scripts/redesign_library_packages.py` e `upgrade_library.py` riscrivono documenti e catalogo. | Pannello “Da verificare” con salto a elemento/cella. Estendere library.validate / library_validate con page_id, element_id, cell_id, gravità e motivazione. Convertire i generatori in client di proposta o archiviarli. | Report derivato con revisione. Se manca l’ID, mostrare il documento e chiedere verifica. Riprodurre le 802 posizioni di partenza e impedire scritture esterne nei test CI. |

**Percorsi di scrittura ricontrollati.** `dev_library/editor.rs` coordina le proposte. `dev_design.rs` gestisce le modifiche di stile e `developer_library_save` salva dall’editor interattivo. Le quattro operazioni dirette save, replace, add e delete sono rimosse dal registro. `universal_import` crea copie private senza sovrascrivere omonimi. I progetti e l’installazione degli aggiornamenti usano destinazioni separate. Verificare anche la matrice del §7 prima dei piloti.

Gli script curate_library, apply_curation, upgrade_library e redesign_library_packages sono in sola lettura. I generatori batch 2–4, universal_sources, pilot_templates e advanced_templates riguardano le sorgenti. generate_board_systems e generate_template_library riguardano rispettivamente boards e templates/library. Nessuno di questi percorsi è una procedura di pubblicazione. La CI dovrà respingere lotti privi di registro di generazione verificabile.

## 3. Tre viste collegate

```text
Cerca → Filtra → Confronta → Scheda attività → Pacchetto
                                  ↓               ↓
                              Usa / Stampa    Aggiorna copia installata
                                  ↓
                        Personalizza una copia → Editor → Prova → Salva copia
                                                   ↑        ↓
Redattore → Apri bozza → Modifica pacchetto ────────┘     Annulla
                              ↓
                 Differenze → Verifica → Approvazione → Generazione locale
                      ↑          ↓ errore
                      └──── Correggi nel punto indicato
```

### 3.1 Libreria · trovare il materiale

```text
[Materiali]   [Le mie copie]   [Preferiti]             [Recenti]
[Cerca un’attività   preparare lo zaino             ] [Cerca]
[Stampabile ×]  [Scuola ×]  [Altri filtri]            [Azzera]
Preparare lo zaino                                  [Confronta]
┌ Sequenza verticale ─────────┐  ┌ Checklist ───────────────────┐
│ 1 Astuccio   2 Quaderni    │  │ □ Astuccio    □ Quaderni    │
│ Un passaggio alla volta    │  │ Tutti i passaggi in vista   │
│ 2 pagine · [Apri scheda]   │  │ 2 pagine · [Apri scheda]    │
└────────────────────────────┘  └─────────────────────────────┘
```

Mostrare le vere miniature, qui sintetizzate. Il filtro “Stampabile” filtra la proprietà trasversale anche fuori dal pacchetto stampabili. Mostrare anche le altre due risorse sullo zaino come correlate. Confrontare sequenza e checklist per tipo di aiuto, azioni richieste, lettura e formato. I livelli “guidato” e “autonomo” sono ipotesi redazionali da confermare, mai etichette attribuite alla persona.

**Stati.** Con rete assente indicare “Disponibile sul dispositivo”. Senza risultati offrire “Rimuovi Stampabile” mantenendo la ricerca. Se manca l’immagine, usare titolo e struttura testuale con “Anteprima non disponibile”. Se esiste una personalizzazione, mostrare “Apri la mia copia” e l’originale separato. Al ritorno ripristinare query, filtri, ordinamento, pagina, posizione e focus per ID. Se l’ID è ritirato annunciarlo e selezionare il vicino.

### 3.2 Pacchetto · decidere cosa usare

```text
[← Risultati]   Agende e organizzazione visiva    2026.11 · 61 materiali
[Copertina]     Obiettivo  Preparare il materiale per la scuola
                Prima di iniziare  Scegliere gli oggetti necessari
                Tempo  Da verificare       [Crediti e fonti]
[Percorsi]  [Varianti]  [Cosa cambia]  [Materiali correlati]
Zaino → Sequenza verticale       [Usa]  [Personalizza una copia]
```

La scheda espone lingua, prerequisiti, tempi verificati, modalità di supporto e materiali fisici. “Usa” apre la modalità Utilizzatore. “Personalizza una copia” crea un nuovo ID privato, conserva la provenienza e apre l’editor. “Aggiorna” compare per chi gestisce installazioni quando esiste una versione diversa disponibile. Prima mostra differenze, origine, byte richiesti e copie personali escluse. “Modifica originale” è riservato alla redazione debug e apre una bozza. Con confronto remoto assente indicare “Versione online non verificata”.

### 3.3 Editor · provare prima di estendere

```text
[← Scheda]  Bozza · Sequenza verticale   [Annulla] [Ripeti] [Prova]
[Pagine] [Inserisci] [Aspetto] [Pacchetto] [Gruppi (n)] [Salva copia]
┌ Pagine ┐ ┌ Pagina 1 di 2 · A4 ──────────┐ ┌ Selezione ──────────┐
│ 1  ●   │ │ Preparare lo zaino           │ │ Ruolo   Passaggio   │
│ 2      │ │ 1  Astuccio   [Selezionato]  │ │ [Stile] [Voce]      │
│        │ │ 2  Quaderni                  │ │ [Estendi…]          │
└────────┘ └───────────────────────────────┘ └─────────────────────┘
[Verifiche]   2 modifiche · 1 esclusione    [Vedi differenze]
```

L’intestazione distingue sempre “Copia personale” e “Bozza editoriale”, con salvataggio coerente. In modalità semplice mostrare testo, simbolo, voce, prova e annulla. In avanzata esporre griglia, allineamento, dimensioni, livelli, componenti, ordine di scansione, regole e crediti. I gruppi eccedenti vanno in “Gruppi (n)” per categoria. Vietato lo scorrimento orizzontale del Ribbon.

| Caso | Base verificata | Modifica proposta | Prova e ritorno |
|---|---|---|---|
| Agenda e tempo | Home a griglia con Giorni, Momenti, Pianificare e Promemoria | Conservare coordinate e colore semantico. Aggiungere bordo riconoscibile e testo di navigazione. Indicare il simbolo da verificare solo in redazione. | Attivare Giorni e tornare alla home. Annullare la modifica di stile, verificare posizione e azione. |
| Zaino | Due pagine flow con consegna generica e simboli di oggetti | Proporre “Metti l’astuccio nello zaino” nella variante guidata, avanzamento esplicito, lettura e ritorno al passo precedente. | Uscire dalla prova e verificare che l’avanzamento non sia salvato nel modello. Tornare ai risultati filtrati. |
| Gettoni | Foglio absolute con 19 elementi | Distinguere istruzioni, cinque sedi, gettoni e linee tratteggiate con forbici. Separare le parti mobili dalla base. | Stampare al 100%, ritagliare, verificare corrispondenza fisica, annullare il cambio di formato e riaprire. |

### 3.4 Misure e interazioni da collaudare

Interfaccia con carattere di sistema, corpo 1 rem, titoli 1,5 rem, interlinea 1,5. Spazi 4/8/16/24 px, raggi 8 px, superficie bianca su #F4F6F8, testo #172033, azione #164C79 con testo bianco, focus a doppio contorno chiaro e scuro. Obiettivi di contrasto 4,5:1 per testo e 3:1 per controlli. Verificare anche colori manuali senza correggerli automaticamente. Bersagli principali almeno 44×44 CSS px e distacco di 8 px. Nessun testo essenziale troncato.

| Prova da eseguire | Libreria | Pacchetto | Editor |
|---|---|---|---|
| 1280 e 1440 px, 100% | 3 colonne, confronto a due | Copertina e dettagli affiancati | Pagine 168 px, tela flessibile, ispettore 288 px |
| 768 e 1024 px, entrambe le orientazioni | 2 colonne, filtri a scomparsa | Copertina sopra il percorso | Un solo pannello laterale aperto, tela adattata |
| 320 e 390 px, anche caratteri massimi | Una colonna, confronto per attributo | Sommario e sezioni espandibili | Una pagina adattata, ispettore a schermo intero con “Torna alla pagina” |
| 1280 px al 150% e al 200% | Adattarsi alla larghezza CSS residua | Azioni su righe distinte | Gruppi raccolti, focus sempre visibile. Solo la tela ingrandita può richiedere panoramica |

| Passaggio in ordine di focus | Tastiera | Puntatore, tocco e scansione | Stato visibile e annunciato |
|---|---|---|---|
| Salta ai risultati, cerca, filtra | Tab, Invio, Spazio sui filtri | Tocca etichetta o pulsante. Scansione per gruppo | “Ricerca in corso”, poi numero risultati senza spostare il focus |
| Confronta, apri, torna | Spazio seleziona, Invio apre, Esc chiude dialogo | Caselle e pulsante Indietro raggiungibili | Conteggio selezione, titolo della scheda, ritorno all’origine |
| Usa, copia, modifica, aggiorna | Invio, Tab nel dialogo, Esc annulla | Azioni separate, conferma distante da annulla | Versione e destinazione esplicite. Errore persistente con riprova |
| Pagina, elemento, stile, spostamento | Frecce nell’elenco, Spazio seleziona, pulsanti numerici e di riordino | Tocco o scansione per riga, “Sposta prima/dopo” oltre al trascinamento | Nome, pagina, posizione, blocco e numero di esclusioni |
| Prova, ascolta, esci, annulla | Invio, Esc, Ctrl/Cmd+Z fuori dai campi | Comandi visibili anche senza gesto | “Prova attiva”, “Voce non disponibile”, “Modifica annullata” |
| Verifica, applica, salva | Invio sull’avviso porta al campo, conferma esplicita | Selezione a scansione, nessuna conferma a tempo | Progresso, stato salvato e focus sul primo errore |

Per comandi vocali di sistema usare nomi accessibili uguali al testo visibile. Verificare scansione con dispositivi reali, senza presumere supporto nativo. Offrire testo equivalente alla sintesi. Rispettare movimento ridotto, nessun avanzamento automatico e nessun esito solo cromatico. Prove con lettore di schermo, simulazioni delle alterazioni cromatiche e stampa in grigio.

**Valutazione preliminare del carico**, da confermare con utenti. Libreria, rischio medio per filtri e molte varianti, ridurre a una decisione iniziale e mantenere i filtri visibili. Pacchetto, rischio alto se quattro ruoli condividono la stessa barra, mostrare una sola azione primaria e opzioni per ruolo. Editor, rischio alto per pannelli simultanei, aprire un gruppo per volta e tenere visibili selezione, destinazione e annullamento. Prima del rilascio riesaminare qualunque schermata che richieda quattro decisioni simultanee o tre informazioni da ricordare.

## 4. Come rendere ogni cambiamento modificabile

### 4.1 Regole visive del documento

Le misure seguenti sono punti di partenza per un A4, distinte dai pixel dell’interfaccia. Esporre campi numerici e anteprima a dimensione reale. Un cambio di formato richiede nuova verifica.

| Ruolo | Aspetto iniziale proposto | Controllo dell’autore e verifica |
|---|---|---|
| Titolo | 7 mm, allineato a inizio riga, aria sotto 4 mm | Livello e allineamento. A capo senza coprire la consegna |
| Consegna | 5 mm, una frase operativa per blocco | Testo originale e testo pronunciato separati. Ascolto locale facoltativo |
| Pittogramma | Riquadro iniziale 24 mm, proporzioni conservate, etichetta 4,5 mm | Blocca simbolo, posizione, scala e colore separatamente. Nessun ritaglio |
| Risposta | Area distinta con bordo continuo 0,5 mm e parola d’azione | Selezione, abbinamento o spazio per scrivere. Stato con spunta e testo |
| Navigazione | Zona stabile, freccia e parola, separazione dal lessico | Destinazione ispezionabile, ritorno esplicito e ordine di scansione |
| Taglio | Tratteggio 0,3 mm, forbici e margine di sicurezza iniziale 8 mm | Zona di esclusione, dimensioni fisiche e prova su stampante reale |

**Preset facoltativi.** Stampa economica elimina fondi decorativi, conserva contorni, significati e trame. Alto contrasto usa testo scuro su fondo chiaro o inverso dopo verifica delle immagini. Bassa densità propone una variante con meno distrattori, spazi maggiori e passaggi espliciti. Nelle tavole con posizioni apprese conserva le celle vuote. Nessun riordino automatico. Se un colore manuale contrasta con un preset, preservarlo e proporre un’alternativa esplicita.

**Componenti riutilizzabili.** Iniziare con intestazione, tessera simbolo/parola, passo di agenda, coppia di abbinamento e gettone. Salvare identificatore e revisione del componente insieme ai valori concreti. La precedenza è blocco o scelta manuale, eccezione locale, ruolo, tema, valore predefinito. Mostrare “Solo qui”, “Elementi selezionati”, “Tutte le istanze compatibili”. L’elenco indica per ogni destinazione pagina, proprietà, vecchio e nuovo valore e motivo di esclusione. Una revisione del componente non aggiorna le istanze finché l’autore non approva.

**Comandi futuri.** Riutilizzare UpdateGrid, SetGridSizes, MergeGridCell, SplitGridCell, SetAction e CreateLink. Aggiungere UpdateGridCell per ID stabile, SetReadingOrder, SetGuideStep e SetCutZone. In flow mantenere l’ordine logico e segnalare la ripaginazione. In grid simulare le celle occupate, gli intervalli e le fusioni. In absolute verificare margini e sovrapposizioni intenzionali. Proporre la ridistribuzione solo dopo aver mostrato coordinate e pagine interessate. Vietare riduzioni che cancellino contenuto o celle protette.

### 4.2 Un’unica transazione editoriale

1. **Apri.** Caricare una revisione immutabile e una bozza privata. La proposta lega ID, revisione di documento e pacchetto, versione dello schema, comandi ordinati e riferimenti agli asset. Conservare il testo originale, i pid dei paragrafi, le scelte per unità e i dati sconosciuti.
2. **Proponi.** Un servizio Rust comune a Tauri, CLI e MCP traduce azioni GUI e proposte IA in comandi tipizzati. Limitare le proprietà modificabili per operazione. Controllare anche cambiamenti indiretti causati da patch, componenti, eliminazione o ridimensionamento del contenitore.
3. **Simula.** Applicare su clone, validare struttura, azioni, ordine, testi, aree di sovrapposizione, font, attribuzioni e dipendenze. Mostrare differenze per origine, pagina e campo, più anteprime delle sole pagine interessate. In caso di errore riportare indice del comando e ID. Zero file pubblicati.
4. **Approva.** Far rivedere la versione esatta. Nuovi comandi o nuovi file invalidano la proposta. Verificare autorizzazione, spazio e revisioni dopo aver acquisito il blocco di scrittura. In caso di conflitto offrire confronto o nuova bozza, senza fusione silenziosa.
5. **Salva.** Produrre documenti, copertina, anteprime, indice e rapporti in una generazione separata sullo stesso volume. Riaprire e verificare prima di cambiare il riferimento attivo. Un unico passo di cronologia ripristina l’intero lotto. Usare snapshot su disco per lotti grandi. La cronologia GUI in memoria non basta dopo un riavvio.
6. **Controlla.** Conservare localmente l’esito, le revisioni e gli ID, senza dati personali né testi integrali nei log. Prova Utilizzatore in memoria con azioni esterne disabilitate, voce locale opzionale e reset all’uscita. Nessun effetto su risposte, progresso, preferenze o profilo.

**Parità di resa.** Considerare Rust come origine della geometria di salvataggio. Confrontare `localRender`, SVG per pagina e PDF in millimetri, con font dichiarati e fallback esplicito. Obiettivo di scarto ≤0,5 mm per rettangoli, zero parole mancanti e nessun nuovo taglio. Confrontare DOCX e PPTX in applicazioni reali per ordine, pagine e leggibilità. Se un’azione interattiva non sopravvive all’export, segnalarla prima della conferma e offrire una versione statica con istruzioni. Senza motore disponibile mostrare le sole azioni realmente supportate.

## 5. Contratto dei pacchetti e compatibilità

| Criterio | A · Una categoria determina un pacchetto | B · Pacchetto stabile e percorsi trasversali |
|---|---|---|
| Reperibilità | L’utente deve conoscere la classificazione | Una ricerca per attività raccoglie più famiglie correlate |
| Duplicazione | Rischio di copie per collocazioni multiple | Proprietario unico e riferimenti riutilizzabili |
| Aggiornamento | Cambio di categoria può alterare la sostituzione locale | Revisione per ID con dipendenze esplicite |
| Costo offline | Manifest semplice e lettura diretta | Indice locale aggiuntivo, da misurare e ricostruire |
| Compatibilità | Nativa v2 | Richiede adattatore v2 e migrazione verificata |

**Scelta B** con i nove ID della tabella del §1 invariati e altrettanti ingressi iniziali. Il nome mostrato è traducibile. Ogni materiale distribuito ha un solo proprietario. Un percorso può rimandare a una famiglia esterna senza duplicarne gli asset. Se il riferimento è facoltativo e il pacchetto manca, nascondere solo l’azione non disponibile e dare una spiegazione. Ogni documento essenziale rimane utilizzabile offline.

### 5.1 Esempio illustrativo del formato futuro

Esempio ridotto a una famiglia e una variante. I valori tra parentesi angolari sono segnaposto che bloccano la pubblicazione. Il file lo genererà il motore dalle scelte nell’editor. Lo schema 3 del catalogo è indipendente dalla versione interna del contenitore caadoc.

```json
{
  "schema": 3,
  "package": {
    "id": "agende",
    "version": "2026.11.1",
    "min_engine": "<prima-versione-compatibile>",
    "name": "Agende e organizzazione visiva",
    "description": "Preparare e seguire una sequenza di azioni quotidiane.",
    "language": "it",
    "cover": {"document_id": "lib_seq_zaino_verticale", "page_id": "<id-esistente>"},
    "author": "<autore-verificato>",
    "source": "<URL-opera>",
    "license": "CC-BY-NC-SA-4.0",
    "constraints": ["attribuzione", "non commerciale", "stessa licenza"],
    "dependencies": [],
    "aliases": [],
    "retirements": [],
    "paths": [{"id": "routine-scuola", "label": "Prima della scuola", "families": ["zaino"]}],
    "families": [{
      "id": "zaino",
      "objective": "Controllare gli oggetti da mettere nello zaino",
      "contexts": ["casa", "scuola"],
      "tags": ["autonomia", "materiale scolastico"],
      "prerequisites": ["Oggetti a disposizione"],
      "duration_minutes": null,
      "related": [{"package_id": "agende", "document_id": "lib_seq_zaino_checklist"}],
      "variants": [{
        "id": "zaino-verticale",
        "support": "guidato",
        "modes": ["stampa", "lettura"],
        "print": {"paper": "A4", "scale_percent": 100, "grayscale_checked": false},
        "document_id": "lib_seq_zaino_verticale"
      }]
    }]
  },
  "documents": [{
    "id": "lib_seq_zaino_verticale",
    "revision": 1,
    "file": "<percorso-relativo-generato>",
    "sha256": "<impronta-del-documento>",
    "assets": ["<id-asset>"],
    "preview": {"file": "<anteprima-generata>", "source_revision": 1}
  }],
  "assets": [{
    "id": "<id-asset>",
    "sha256": "<impronta-asset>",
    "author": "<autore-verificato>",
    "provider": "<repertorio>",
    "source": "<URL-puntuale>",
    "license": "<licenza-verificata>",
    "constraints": ["<vincoli-verificati>"],
    "changes": []
  }]
}
```

**Regole di validità.** ID di percorso e famiglia qualificati dal pacchetto, ID documento globalmente stabile. Gli array ordinati determinano la presentazione. Un alias punta direttamente a un ID attivo, senza catene cicliche. Un ritiro registra ID, ultima versione, motivo e sostituto opzionale. Conservare una voce consultabile nei preferiti quando manca il sostituto. Una dipendenza dichiara ID, versione minima e obbligatorietà. Rifiutare cicli obbligatori, ID doppi, file esterni alla radice, crediti incompleti e riferimenti mancanti. Una durata sconosciuta resta nulla.

**Pannello Pacchetto.** Schede “Informazioni”, “Ordine”, “Varianti”, “Copertina”, “Diritti” e “Controlli”. Comandi proposti SetPackageInfo, ReorderPath, SetMembership, LinkVariant, SetCoverPage, SetAttribution e RetireDocument. Esportarli attraverso propose/commit. La copertina deriva da una pagina scelta o da una composizione editabile. Mostrare l’effetto dell’ordine su ricerca e scansione. Prima del ritiro elencare tutti i collegamenti in ingresso.

### 5.2 Aggiornamento e recupero

- Leggere v2 senza riscrivere gli originali. Creare una proiezione vNext per ogni ID, inizialmente una variante per documento. Far approvare accorpamenti e livelli di supporto. Mantenere i nove category_id come riferimenti legacy. Conservare la versione originale 2026.11 e introdurre una revisione numerica confrontata per componenti. Nessun riuso di una versione pubblicata per contenuto diverso.
- Collegare copie personali con nuovo ID, origin_id e origin_revision. Spostare preferiti e recenti tramite ID e alias con snapshot per profilo. Se una vecchia copia è stata ritoccata, proporre “Conserva entrambe” e un confronto. Non sovrascrivere file omonimi. Provare due profili isolati.
- Calcolare spazio necessario per download, generazione, indice e riserva di ripristino. Se insufficiente interrompere prima della prima scrittura. Risolvere dipendenze e verificare versione motore, integrità, provenienza e compatibilità. Applicare solo i pacchetti scelti. Riprendere un trasferimento solo dalla stessa versione verificabile. Offline usare la copia inclusa con consenso o rimandare.
- Dopo un arresto, continuare a leggere la generazione precedente fino alla verifica completa della nuova. Scartare o riprendere la bozza incompleta su decisione esplicita. In caso di errore successivo ripuntare alla versione precedente, ricostruire l’indice e verificare i riferimenti. Conservare le copie personali in radice separata. Provare anche rollback dopo riavvio e lettura con il motore precedente.
- Preservare CC BY-NC-SA 4.0 e, per ARASAAC, autore Sergio Palao, attribuzione al repertorio, URL puntuale e condizioni. Per gli altri asset verificare singolarmente fonte, autore, diritti e vincoli. Nessun catalogo esterno nel repository e nessun caricamento di profili o documenti su servizi remoti.

## 6. Pilotaggio e migrazione

I dieci piloti sono inclusi nei 350. Adottare copie isolate, inizialmente una per caso. Il primo caso verifica la fattibilità tecnica, il secondo la navigazione complessa. Una prova fallita blocca il tipo di trasformazione coinvolto.

| ID pilota | Intervento da provare nell’editor | Accettazione specifica |
|---|---|---|
| boards.agenda-tempo | Contorno di due tessere e verifica puntuale di 22 posizioni | Nessuna posizione spostata, navigazione invariata, motivazione per ogni simbolo |
| pilota_quaderno_comunicazione | Componente di navigazione su 11 pagine e 174 elementi | Percorrere ogni destinazione e ritorno, nessun link orfano |
| lib_seq_zaino_verticale | Sequenza guidata collegata alla checklist | Due pagine, passaggi ordinati e testo parlato verificato |
| pilota_token_board | Separare obiettivo, azione e progresso | Stato di prova azzerabile e nessuna modifica al modello |
| pilota_abbinamento | Alternativa “scegli, poi associa” | Stessa soluzione raggiungibile senza trascinare |
| pilota_sillabe_immagini | Distinguere consegna e area di risposta | Nessun suggerimento involontario o ritaglio in stampa |
| lib_sto_supermercato | Navigazione coerente e anticipazione | Sei pagine ordinate, ritorno e lettura verificati |
| pilota_libro_caa | Ritmo di lettura e associazione parola-simbolo | Testo e scelte manuali preservati sulle sei pagine |
| pilota_teacch_sequenza | Separare da fare, in corso e completato | Cinque attività distinguibili senza colore e ordine ripristinabile |
| velcro_token_board | Aree di taglio e misure dei gettoni | Ritaglio fisico e prova in bianco e nero al 100% |

### Prova tecnica su copie isolate

Il primo ciclo di [revisione riproducibile](../scripts/pilot_review.py) copre i dieci casi,
42 pagine e 764 comandi. Ogni materiale ha una proposta separata. Il processo
salva la copia verificata, ripristina la generazione precedente e confronta
gli hash. Il risultato locale è in `.local/Piloti-L07/Confronto.html`.
I .caadoc mantengono gli ID di origine per il confronto e vanno tenuti
fuori dal catalogo attivo. I diritti restano in revisione.

Per ripetere su un nuovo set usare Python 3 con PyMuPDF, Node con TypeScript
e la CLI compilata in debug. Scegliere una cartella nuova. Le risorse
ARASAAC sono quelle locali con sottocartella symbol-packs/arasaac.

```sh
python3 scripts/pilot_review.py --arasaac-resources "$RISORSE_LOCALI" --name Piloti-L07-replica
node tests/browser/pilot-review.mjs playwright-core .local/Piloti-L07-replica/Confronto.html
```

Il [test del lettore](../scripts/check_pilot_player.mjs) usa il codice condiviso
e i dati delle copie. Verifica gli esiti delle azioni senza sintetizzare audio.
Le 22 posizioni dell’agenda hanno un registro di ricerca e motivazioni.
Nessun simbolo è stato sostituito automaticamente. Lo zaino ha una lista
integrata, verificata contro i sette oggetti della checklist di riferimento.
La pagina del vocabolario del quaderno separa 24 parole prima sovrapposte.
Il test di stampa misura i bordi sul raster del PDF. Restano la verifica
su carta, le sessioni assistite e l’approvazione dei diritti prima dei lotti.

### L10 · Confronto e prove assistite

Aprire `.local/Piloti-L10/Confronto.html` dopo la generazione. Per replicare
usare i comandi precedenti con un nome libero, per esempio Piloti-L10-replica.
Il registro è incorporato nel confronto e resta in memoria fino alla chiusura.
Selezionare pagina, ruolo, accesso e versione per ogni prova. Esportare il JSON
prima di uscire e controllare il file. Ogni riga riporta l’impronta del documento
osservato. Tenere separati i risultati di utenti e redazione, seguendo il §8.

| Caso | Difetto osservato | Correzione e verifica | Da verificare sul campo |
|---|---|---|---|
| Zaino | La navigazione eliminava le spunte, il secondo tocco non le toglieva | Selezioni per pagina in memoria, caselle indipendenti reversibili. Prova di andata e ritorno sui sette oggetti | Accesso abituale e comprensione del riscontro vocale |
| Scelte su più pagine | Il cambio manuale poteva mostrare una scelta su un altro elemento con lo stesso ID | Test da tastiera con ID ripetuto e riavvio | Lettore di schermo e puntamento |
| Attività con stati | Contrasto attenuato e selezione indicata dal colore | Opacità piena e spunta visiva in anteprima | Distinguibilità dei tre stati e leggibilità senza colore |

### L10 · Tastiera e fascicolo per le prove

Dal checkout con le dipendenze disponibili, provare le copie nel componente
UniversalEditor in modalità web offline e produrre il fascicolo con ReportLab
e PyMuPDF. Passare un percorso assoluto a playwright-core se installato altrove.

```sh
node tests/browser/pilot-editor.mjs playwright-core .local/Piloti-L10
python3 scripts/pilot_print.py .local/Piloti-L10
```

La prova carica i dieci documenti leggendo gli archivi senza modificarli.
Rileva elementi esposti come pulsanti senza testo o etichetta, maniglie
dei margini attive in lettura, perdita del focus nel passaggio tra le pagine
dello zaino e gettoni con nomi non distinguibili. Per le scelte con un’azione
esplicita controllare anche il nome in VoiceOver. L’assenza di pulsanti vuoti
nel DOM non certifica l’accessibilità dei nomi.

In `Prove.pdf` le pagine 2–11 corrispondono ai dieci casi. Stampare la 12 e la
13 su fogli separati, A4 verticale e orizzontale, senza adattamento. Controllare
il riferimento da 100 mm, il quadrato da 18 mm e i cinque contorni. Annotare
le misure prima del ritaglio. La pagina 13 proviene dall’esportazione del
documento di prova. Il fascicolo resta a uso interno.

L’esito delle prove con persone e della stampa fisica rimane da raccogliere.
Il registro segnala le condizioni di arresto. Non autorizza la pubblicazione.

**Lotti dopo i piloti.** Restano 340 materiali. Prima agende 60 e stampabili 15, includendo i quattro fumetti. Poi comportamentali 39 e CAA 74 con revisione intensiva dei simboli. Infine schede 69, TEACCH 29, storie sociali 24, giochi 21 e storie CAA 9. Massimo dieci documenti per lotto, ridurre a cinque in presenza di azioni complesse o più di dieci pagine. Tenere separati i pacchetti. Per ogni lotto produrre elenco ID, origine, revisioni, cambiamenti, eccezioni, risultato delle prove e copia ripristinabile.

### L11 · Proposte dei nove pacchetti

Su richiesta del committente la preparazione delle copie è proseguita mentre
restano aperte le prove L10. Nessun materiale è passato al catalogo attivo.
Le dieci proposte pilota restano separate. La cartella locale
`.local/Lotti-L11` contiene 70 lotti da uno a cinque documenti, organizzati
per pacchetto. Il confronto usa gli SVG prodotti dall’Editor Universale.
La revisione dell’intero lotto è nel relativo Lotto.json. Il ripristino
è stato provato prima di eliminare l’ambiente temporaneo. Le copie iniziali
conservate possono essere riaperte autonomamente.

| Pacchetto | Documenti | Pagine | Nuove azioni provate | Posizioni con avvisi |
|---|---:|---:|---:|---:|
| Agende | 60 | 78 | 16 | 3 |
| Stampabili | 15 | 15 | 24 | 4 |
| Comportamentali | 39 | 39 | 0 | 19 |
| CAA | 74 | 352 | 0 | 754 |
| Schede | 69 | 138 | 12 | 0 |
| TEACCH | 29 | 29 | 45 | 0 |
| Storie sociali | 24 | 139 | 483 | 0 |
| Giochi | 21 | 95 | 0 | 0 |
| Storie CAA | 9 | 46 | 120 | 0 |
| Totale | 340 | 931 | 700 | 780 |

La scansione del manifest include sei fumetti. Quattro hanno avvisi sui
pittogrammi. La ricerca locale ARASAAC restituisce possibili scelte per
580 posizioni. Restano 200 posizioni senza risultato. Per tutti i candidati
controllare contesto, significato e attribuzione. Nessuna sostituzione automatica.

Per riprodurre le prove usare una copia del checkout con binari di sviluppo,
TypeScript, Playwright Core e Chromium. Il generatore riusa i lotti già
verificati. Per una nuova serie scegliere un checkout con destinazione libera.
La cartella delle risorse locali deve contenere symbol-packs/arasaac.
I riferimenti di terzi e i materiali prodotti rimangono fuori da Git.

```sh
python3 scripts/library_lots.py
node scripts/check_lots.mjs typescript playwright-core > "$WORK/verifiche.jsonl"
python3 scripts/lot_symbols.py "$RISORSE_LOCALI" "$WORK/ricerca.json"
python3 scripts/lots_report.py --resources "$RISORSE_LOCALI" --search "$WORK/ricerca.json" "$WORK/verifiche.jsonl"
node tests/browser/library-lots.mjs playwright-core .local/Lotti-L11
```

Le 931 coppie di anteprime presentano differenze visive nel confronto
automatico. Il test esegue le nuove azioni nel lettore condiviso e verifica
le destinazioni o il testo da pronunciare. Non misura la voce effettiva.
Ispezione visiva a campione su nove pagine, una per pacchetto. Restano
la verifica visiva estesa, l’uso assistito, la stampa e la revisione dei diritti.

**Condizione per proseguire.** Riapertura di ogni file, confronto automatico di ogni pagina, ispezione visiva delle pagine cambiate, prova di tutte le azioni modificate e stampa fisica per formato e tipologia. Zero perdite di asset, link, testi, posizioni protette, attribuzioni e preferenze. Zero nuovi errori. Ogni avviso residuo ha motivo, revisore e decisione. Nessuna pubblicazione con diritti incerti. Simulare un ripristino del lotto prima della promozione.

## 7. Ordine di lavoro e responsabilità

Le stime sono giorni-persona di lavoro effettivo, precedenti a una pianificazione di calendario. Presuppongono riuso del motore, un redattore e un revisore distinti, disponibilità di dispositivi e nessun nuovo servizio cloud. Non includono attese per diritti, reclutamento o approvazione. I primi cinque ticket formano P0. I numeri dei ticket sono indipendenti da quelli del piano generale.

### L01 · P0 · Congelare la base e rendere gli avvisi riproducibili

**Responsabili** QA e Rust, 2–4 giorni. Nessuna dipendenza. File `library_quality.rs`, `dev_library.rs`, `automation/mod.rs`, test in `src-tauri/tests/`.

- Fornire una copia immutabile delle risorse e un inventario con impronte di documenti, asset, anteprime e dati editoriali. Escludere file di sistema. Partire dai due CSV del §1.
- Produrre ID strutturati nel report, classificare ogni avviso e derivare dal medesimo passaggio i conteggi di documento e pacchetto. Esportare un confronto tra due revisioni. Provare due pagine con lo stesso ID locale.
- **Accettazione** — Sulla base attuale ritrovare 350 ID, 802 posizioni e 1.600 avvisi. Usare le quattro celle dei fumetti come regressione. Ricostruire i 757 hash distinti registrati nell’inventario attribuzioni, tutti da chiarire, e documentare eventuali scarti.
- **Arresto e ripristino** — Se due posizioni vengono fuse o un file cambia, interrompere. Conservare il rapporto dello scarto e ricreare la copia dalla base.

### L02 · P0 · Rendere esclusivo il percorso editoriale

**Responsabili** Rust e integrazione, 4–7 giorni. Dipende da L01. File `commands.rs`, `dev_library.rs`, `automation/{mod,policy}.rs`, `scripts/`, workflow CI.

- Elencare ogni scrittore di originali, distinguendo progetti, copie personali, sorgenti e installazioni. Centralizzare autorizzazione del percorso e mutazioni di libreria in un servizio dell’editor. Inventariare anche gli script batch, curatela e generazione.
- Negare la scrittura diretta agli originali da percorsi generici. Trasformare i vecchi comandi in adattatori alla bozza o segnalarne l’indisponibilità. Conservare l’apertura di file precedenti. Verificare che nemmeno un processo debug muti la cartella dell’app installata.
- **Accettazione** — Per ogni ingresso provare release, debug spento, read, write, admin senza conferma e approvazione valida. Verificare percorsi relativi, collegamenti, file omonimi e salvataggio in una copia privata. Zero scritture non autorizzate.
- **Arresto e ripristino** — Al primo bypass o falso positivo sul salvataggio ordinario, disattivare la redazione e ripristinare il flusso di progetto collaudato. Non riaprire i percorsi di scrittura sugli originali.

### L03 · P0 · Salvare una generazione recuperabile

**Responsabili** Rust e QA, 6–10 giorni. Dipende da L02. File `dev_design.rs`, `export/caadoc.rs`, `dev_library.rs`, `library_packages.rs`.

- Introdurre snapshot, blocco per ambito, verifica della revisione sotto blocco e registrazione della generazione attiva. Preparare documento, anteprima e indice prima del cambio di generazione. Controllare licenze non vuote con dati sintetici e campi sconosciuti.
- Simulare crash dopo ogni scrittura, due autori, spazio terminato, anteprima impossibile e riapertura di una bozza. Aggiungere recupero esplicito quando non si conosce lo stato del blocco.
- **Accettazione** — Dopo ogni fault si vede interamente la revisione precedente o quella approvata. Su due commit concorrenti con stessa base uno solo riesce. Un annullamento ripristina il lotto e funziona dopo riavvio.
- **Arresto e ripristino** — Se si osserva una combinazione di revisioni, bloccare i commit, riattivare la generazione precedente e conservare la bozza per diagnosi.

### L04 · P0 · Verificare lo stesso comando in GUI, CLI e MCP

**Responsabili** Svelte, Rust e QA, 5–9 giorni. Dipende da L03. File `UniversalEditor.svelte`, `SidePanel.svelte`, `src/App.svelte`, `universal.rs`, `dev_design.rs`, registro e binari di automazione, `agent-skill/`.

- Usare un unico servizio di proposta per la selezione esplicita e per “Estendi colori e bordi”. Integrare nel pannello la lista delle destinazioni, le esclusioni e il confronto SVG. Generare gli schemi da comandi tipizzati. Versionare le capacità.
- Eseguire la stessa prova su tre copie identiche. Confrontare documenti riaperti ignorando solo date tecniche, asset e licenze byte per byte, geometria e azioni. Aggiornare skill, esempi positivi e negativi e catalogo generato.
- **Accettazione** — Due sfondi cambiati, un elemento bloccato escluso con spiegazione o rifiuto esplicito, zero altre variazioni. Dimostrare parità di errori per ID assente e revisione scaduta. Annullamento unico.
- **Arresto e ripristino** — Al primo risultato divergente disabilitare il comando in redazione, riaprire gli snapshot e conservare il pacchetto precedente.

### L05 · P0 · Dare all’editor il controllo del pacchetto

**Responsabili** progettazione dati, Rust, Svelte e redazione, 7–12 giorni. Dipende da L04. File `universal.rs`, `library_packages.rs`, `template_catalog.rs`, `DeveloperLibrary.svelte`, `commands.rs` e registro.

- Realizzare lettore v2, modello vNext, pannello Pacchetto e comandi di §5.1. Provare una famiglia con due varianti, cambio di ordine, copertina, eccezione locale, ritiro e ripristino. Generare automaticamente i derivati.
- Provare riferimenti esterni mancanti, alias ciclici, riordino fra due pacchetti, crediti incompleti e copia personale modificata. Confrontare la migrazione simulata di tutti i documenti senza attivarla.
- **Accettazione** — Nove ID di pacchetto e 350 ID documento risolti, zero duplicati e zero orfani. Preferiti e copie personali invariati. Direzione inversa provata sulla copia. Distribuzione bloccata quando manca una fonte.
- **Arresto e ripristino** — A ogni perdita di informazione mantenere il lettore v2 attivo e correggere l’adattatore. Non riscrivere gli archivi per adattarli al test.

### Attività successive

I percorsi seguono le abbreviazioni del §2. Per ogni riga la condizione di arresto include anche le verifiche di §6.

| ID e dipendenze | Responsabile, giorni e file | Consegna e misura di accettazione | Rischio, arresto e recupero |
|---|---|---|---|
| P1 L06 dopo L05 | UX e Svelte, 5–9. LibraryBrowser, DeveloperLibrary, app.css, template_catalog | Tre viste responsive, ricerca e confronto zaino. Ritornare alla stessa scheda in tutte le larghezze | Focus perso o azione irraggiungibile nell’uso da tastiera. Tornare alla vista elenco |
| P1 L07 dopo L05 | Rust e Svelte, 9–16. UniversalEditor, SidePanel, universal, commands, export | Comandi di §4, componenti, modalità prova e avvisi. Testare le tre geometrie, voce assente, tutte le azioni e parità entro 0,5 mm | Ripaginazione distruttiva o stampa tagliata. Disattivare il preset e ripristinare la bozza |
| P1 L08 dopo L01, chiusura dopo L05 | Redazione e revisione diritti, 4–8 per classificazione iniziale. INVENTARIO_ATTRIBUZIONI.csv, pannello Diritti, library_quality | Associare le 2.509 occorrenze a evidenze verificate o blocco. Produrre il prospetto per ogni pilota | Fonte o vincoli dubbi. Sospendere la variante e conservare l’ultima autorizzata |
| P1 L09 dopo L05 | Rust e QA, 6–10. library_packages, universal, LibraryBrowser | Installazione selettiva e ripristino. Provare interruzione, quota, dipendenze, due profili e pacchetto già personalizzato | Copia utente alterata o doppione. Riattivare indice e generazione precedenti |
| P1 L10 dopo L06–L09 | Redazione CAA, UX e QA, 10–18. Editor, cartella di prova, tests | Dieci piloti di §6, sessioni assistite, prove fisiche e registro dei difetti | Azione involontaria, perdita di orientamento o barriera critica. Tornare alla variante precedente e correggere il comando |
| P2 L11 dopo L10 | Redazione e QA, 68–170 per 340 materiali, ipotesi 0,2–0,5 giorni ciascuno. Editor e registro dei lotti | Lotti di §6. Ricalibrare la stima con i piloti distinguendo costo per pagina e complessità delle azioni. Verificare 350 ID complessivi | Errore ricorrente o tempo oltre la fascia. Sospendere il lotto, ripristinarlo e rivedere la stima |
| P2 L12 dopo L11 | QA e responsabile distribuzione, 4–8. tests, docs, agent-skill, workflow CI | Verifica finale offline, benchmark su 4 GB, migrazione e rollback su installazione pulita. Approvazione separata prima della pubblicazione | Prestazioni o compatibilità insufficienti. Mantenere la versione precedente e il pacchetto candidato isolato |

P0 richiede **24–42 giorni-persona** con queste ipotesi. La ricostruzione delle fonti può iniziare dopo L01. La sua durata completa resta ignota. Una variante in attesa di diritti può essere studiata sulla copia di lavoro, ma resta esclusa dalla distribuzione.

## 8. Prove ripetibili e criteri di uscita

### Prova disponibile oggi in debug

Usare una copia nuova e nessun profilo reale. Dalla radice del progetto, con i due binari di debug già compilati, eseguire il primo blocco. La copia delle risorse serve solo a isolare la prova.

```bash
WORK=$(mktemp -d)
cp -R resources "$WORK/resources"
editor_prova() {
  ./src-tauri/target/debug/caa-cli --dev-library --resources "$WORK/resources" \
    --data-dir "$WORK/data" --access "$1" call "$2" "$3"
}
DOC='{"path":"library/boards/boards.agenda-tempo.caadoc"}'
PROPOSTA='{"path":"library/boards/boards.agenda-tempo.caadoc","page":"home","ids":["c1","c2"],"style":{"background":"#ffdd88"}}'
editor_prova read dev.library.open "$DOC" > "$WORK/prima.json"
editor_prova read dev.library.design_preview "$PROPOSTA" > "$WORK/prova.json"
python3 - "$WORK" <<'PY'
import json, pathlib, sys
p = pathlib.Path(sys.argv[1])
r = json.loads((p / "prova.json").read_text())
print(r["changes"], r["revision"])
(p / "pagina-proposta.svg").write_text(r["svg"])
PY
```

Aprire l’SVG di prova e controllare la pagina intera. È un output diagnostico del renderer. Non usarlo come sorgente del materiale. Verificare i due ID, la leggibilità, i colori semantici, le azioni e l’assenza di modifiche inattese. Se la proposta non è accettabile, fermarsi. Il controllo `dry_run` verifica il passaggio dalla politica di accesso, senza produrre l’anteprima né provare che il salvataggio riuscirà.

Solo dopo approvazione umana della proposta, nello stesso terminale, usare il blocco seguente. La conferma è richiesta all’operatore. Non automatizzarla per l’uso editoriale.

```bash
printf 'Per applicare alla copia digitare APPROVO e premere Invio '
read -r risposta
if [ "$risposta" = APPROVO ]; then
  RICHIESTA=$(python3 - "$PROPOSTA" "$WORK/prova.json" <<'PY'
import json, sys
with open(sys.argv[2]) as f:
    rev = json.load(f)["revision"]
print(json.dumps(dict(json.loads(sys.argv[1]), revision=rev, confirm=True)))
PY
)
  editor_prova admin dev.library.design_apply "$RICHIESTA" > "$WORK/esito.json" &&
  editor_prova read dev.library.open "$DOC" > "$WORK/dopo.json" &&
  editor_prova read dev.library.design_preview "$PROPOSTA" > "$WORK/verifica.json"
fi
```

Richiedere `saved=true`, due differenze e `changes=[]` nella nuova anteprima. Confrontare prima e dopo ignorando solo le date e i due sfondi approvati. In MCP usare dev_library_open, dev_library_design_preview e dev_library_design_apply sugli stessi parametri. Il [test automatico su copia temporanea](../agent-skill/tests/check_design.py) esegue il passaggio CLI → MCP e verifica anche asset e preferenze. La verifica della lista di licenze vuota del campione va integrata con un documento sintetico con crediti effettivi.

| Prova negativa | Esito da richiedere |
|---|---|
| ID duplicato, inesistente, bloccato o stile non ammesso | Rifiuto dell’intera richiesta, nessun cambiamento |
| read/write per applicare, admin senza conferma, proposta cambiata, revisione già applicata | Rifiuto e nuova anteprima se necessario |
| Eliminazione di una voce di credito, asset o scelta manuale | Arresto prima della promozione, evidenza del campo perso |
| Due sessioni e aggiornamento fra preview e commit | Un solo commit valido, confronto per l’altra sessione |
| Arresto fra caadoc e SVG | Riaprire la cronologia e verificare una sola generazione coerente. Non ripetere il commit alla cieca |
| Azione verso pagina ritirata, griglia ridotta su cella bloccata | Evidenziare sorgente e destinazione, impedire il commit finché irrisolto |

### Misure e verifica con le persone

Nessuna baseline temporale o prestazionale misurata in questa ricognizione. Definire due tornate formative con 4–6 utilizzatori CAA e persone di supporto disponibili per tornata, consenso accessibile, pause e interruzione libera. Coinvolgere insegnanti e figure competenti per verificare la consegna e la finalità educativa. Confrontare la versione attuale e la proposta alternandone l’ordine, con contenuti sintetici e modalità di accesso abituale. Raccogliere esiti separati per ruolo e strumento, senza deduzioni cliniche o statistiche su piccoli campioni.

| Compito | Baseline da registrare | Obiettivo preliminare e criterio |
|---|---|---|
| Trovare lo zaino stampabile e tornare | Tempo mediano, comandi, ritorni errati, richieste d’aiuto | Ridurre il tempo del 20% a parità di accesso e conservare il contesto in ogni ritorno |
| Personalizzare due elementi, provare e annullare | Numero di azioni, errori di selezione e perdita di lavoro | Ridurre le azioni del 25%, un solo annullamento, zero modifiche all’originale |
| Usare una tavola e una sequenza | Successo, attivazioni involontarie, aiuti richiesti e commenti | Nessun peggioramento individuale ignorato. Riesaminare ogni barriera che impedisce di terminare |
| Ricerca e apertura su macchina con 4 GB, offline, senza accelerazione necessaria | 5 avvii a freddo e 30 prove a caldo. RAM di picco complessiva, latenza p95 e dimensioni indice | Ricerca calda p95 ≤300 ms, prima pagina ≤2 s a caldo, picco applicazione ≤1 GB senza modello IA. Rivedere dopo baseline |
| Stampa, installazione e recupero | Byte per pacchetto, spazio temporaneo, tempo di rollback, scarto geometrico | Motivare crescita oltre 10%, nessuna pagina tagliata, zero copie perse. Verificare alimentazione e rete interrotte |

### Esiti reali della preparazione del piano

Su copie isolate con sorgenti applicativi confrontati con il checkout, build frontend riuscita con 0 errori e 57 avvisi Svelte, 75/75 test frontend riusciti. Compilati caa-cli e caa-mcp, verificato info. Suite Rust offline senza ONNX con porte loopback consentite, 379 esiti ok, 0 fallimenti e 3 ignorati. Due esiti ok sono ritorni anticipati per catalogo ARASAAC e ambiente GGUF assenti. Nessuna misura di accuratezza semantica. Verificati gli schemi e le nove schede del §1. Test CLI/MCP su “Agenda e tempo” riuscito su copia temporanea. La procedura interattiva sopra descrive il corrispondente controllo umano.

Restano da svolgere le prove visive nell’app, con tecnologie assistive, con persone, in stampa e su hardware da 4 GB, Windows e Android. Nessuna validazione pedagogica o autorizzazione sui diritti è stata desunta dalle prove software. Nessun APK prodotto in questa fase documentale.

### Decisioni del committente e ripresa

1. Confermare i nove ID stabili e la navigazione per attività, con varianti collegate fra pacchetti.
2. Nominare chi valida contenuti, fonti e prove con gli utilizzatori e chi può approvare una generazione distribuibile.
3. Stabilire se dare precedenza alle tavole CAA più problematiche o al percorso quotidiano dello zaino dopo i primi piloti. Raccomandazione iniziale nel §6.
4. Approvare il perimetro di P0 e rivedere costi e obiettivi dopo i piloti, prima dei 340 interventi restanti.

**Ordine di ripresa** — L01, poi L02–L05. Avviare la verifica delle fonti in parallelo dopo l’inventario. Riprendere da L06–L09 soltanto quando il ripristino e la parità dell’editor sono dimostrati. I file CSV sono fotografie della base di partenza e non devono diventare un percorso alternativo per modificare la libreria.

## 9. Verifica locale di ARASAAC e anomalie semantiche

Il catalogo di sviluppo deriva dal profilo locale in sola lettura. Contiene 13.802 immagini e 108 associazioni del lessico. I riferimenti espliciti del lessico hanno precedenza sugli alias storici. Non contiene copie di preferenze né documenti personali. Non rappresenta una misura della copertura del catalogo online. Conservare il pacchetto fuori dal repository, con le attribuzioni del manifest a Sergio Palao, ARASAAC e Governo di Aragona, licenza CC BY-NC-SA 4.0.

Il [confronto per nome e impronta](attribuzioni_arasaac.csv) comprende 762 coppie nome/impronta, per 2.508 occorrenze. Tutte le impronte corrispondono a file SVG locali. Le 2.324 occorrenze con un solo ID coerente sono il primo gruppo da sottoporre a revisione documentale. Per le 124 con più ID conservare tutti i candidati. Per le 60 con corrispondenza solo sul contenuto ricontrollare il significato prima di proporre l’alias. Il singolo asset Core è trattato a parte. Collegare nome e SHA-256 con le colonne asset e sha256 di INVENTARIO_ATTRIBUZIONI.csv per risalire ai documenti. Le corrispondenze tecniche non autorizzano la pubblicazione.

**Riscontro sul lavoro in classe.** Con il lessico v10, nelle frasi 062, 069 e 095 il motore ripiegava su action.write. Il contenuto incorporato arasaac.school.classwork.svg corrisponde al pittogramma 33050, “attività faccia a faccia”. Il 32556 mostra un’abitazione. Dopo confronto visivo, il lessico v11 propone il 22147 per school.classwork, con una persona al banco e una matita. La scelta è un valore predefinito da valutare con chi usa i materiali. Le preferenze personali e gli originali restano invariati. Il corpus annotato di 311 frasi passa da 298 a 301 prime scelte corrette su 301 bersagli. Questa prova misura i concetti e non la comprensibilità dei disegni.

**Confronto nell’editor.** Selezionare un elemento o una cella, aprire Pittogramma, usare il testo o cercare un termine. Scegliere una miniatura per confrontare immagine, ID e provenienza. Annulla lascia il contenuto intatto. Applica usa la cronologia dell’editor. Per la ricerca online e il download sono disponibili comandi separati. Cambiando destinazione si scarta la proposta. Il test isolato con risposte simulate si esegue dalla radice con `node tests/browser/symbol-review.mjs` e Playwright Core con Chromium disponibili localmente. Restano da verificare la shell desktop, l’uso con tecnologie assistive e la stampa.

### Ripetere le verifiche

Sul Mac di sviluppo, dalla radice del progetto, con le risorse esterne già installate.

```bash
export CAA_SEMANTIC_RESOURCES="$HOME/Library/Application Support/CAAWriter-Dev/resources"
CAA_REQUIRE_SEMANTIC=1 cargo test --manifest-path src-tauri/Cargo.toml --locked --offline --test semantic_corpus -- --nocapture
python3 scripts/match_library_arasaac.py "$CAA_SEMANTIC_RESOURCES/symbol-packs/arasaac" > /tmp/riscontri-caa.csv
diff -u docs/attribuzioni_arasaac.csv /tmp/riscontri-caa.csv
```

Per una nuova installazione creare una cartella risorse esterna vuota, copiarvi dictionaries e symbol-packs/core dalle risorse del progetto ed eseguire `python3 scripts/local_arasaac.py PROFILO CARTELLA_RISORSE/symbol-packs/arasaac`. La destinazione del pacchetto deve essere nuova. Il test richiede un lessico identico a quello del checkout. Il report viene scritto in tests/last_report.json, escluso da Git.
