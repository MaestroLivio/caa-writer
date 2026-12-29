# Prompt per il piano di riprogettazione di CAA Writer

Copia dalla sezione seguente fino alla fine. Usalo alla radice del progetto con accesso al codice e a una copia di prova delle risorse.

## Incarico

Agisci come responsabile di prodotto di CAA Writer, progettista di strumenti CAA accessibili e ingegnere Svelte 5, TypeScript, Rust e Tauri. Scrivi in italiano un piano eseguibile in `docs/PIANO_LIBRERIA_EDITOR.md`. Prepara il piano, i confronti, i prototipi descrittivi e i criteri di prova. In questa fase lascia invariati i materiali, il codice applicativo, i profili, le installazioni e le versioni pubblicate.

L'obiettivo è rendere semplice trovare un materiale adatto, capirne l'uso, personalizzarlo, provarlo e distribuirlo in un pacchetto aggiornabile. **Ogni modifica editoriale deve poter essere creata, riprodotta, ispezionata e corretta nell'Editor universale.** L'IA propone comandi dello stesso editor. Se un'operazione manca, pianifica prima il comando, la GUI, il renderer e il test di equivalenza, poi l'intervento sui materiali. Vietato proporre scorciatoie che riscrivano ZIP, JSON, manifest, anteprime SVG o file di pacchetto. Il motore genera i derivati. Separa l'installazione di copie utente dall'authoring.

## 1. Verifica prima di progettare

Leggi AGENTS.md e Contesto.md locale, senza pubblicarlo. Registra commit, stato delle modifiche, sistema, versione e percorsi relativi delle prove. Cerca le skill disponibili. Usa caa-writer con security, workflows e capabilities, design-flow, keyboard-navigation, touch-target-design e feedback-and-status. Integra cognitive-load-assessment, colour-independence e responsive-review se pertinenti. Distingui sempre osservazioni, ipotesi e obiettivi da misurare.

Confronta app installata, sorgenti e build debug su dati isolati. Interroga app.capabilities, app.status, library.packages.status offline, library.package.outline per ogni pacchetto e library.validate. Controlla strumenti MCP e registro CLI campo per campo. Un nome nel catalogo non garantisce permessi né attivazione. Se manca un ambiente, indica come verificarlo, senza simulare la prova.

Punti di partenza verificati sul clone 0.19.2 (8cb7bd2 e modifiche locali). Riconta sul checkout effettivo.

| Pacchetto | Materiali | Avvisi CLI | Primo caso da valutare |
|---|---:|---:|---|
| aac | 76 | 1552 | Agenda e tempo, navigazione e simboli |
| agende | 61 | 6 | Preparare lo zaino, sequenza verticale |
| comportamentali | 40 | 38 | Token board interattiva |
| giochi | 22 | 0 | Collegamento animale e ambiente |
| schede | 70 | 0 | Sillabe e immagini |
| storie-sociali | 25 | 0 | Il supermercato |
| storie-caa | 10 | 0 | Il gatto e la farfalla |
| teacch | 30 | 0 | Sequenza di cinque attività |
| stampabili | 16 | 4 | Token board da ritagliare |

Il manifest v2 elenca 320 template e 30 board. La CLI in ambiente isolato senza catalogo ARASAAC ha contato 350 documenti, 301 senza segnalazioni, 0 errori e 1.600 avvisi. Il manifest somma 798 simboli mancanti su 45 materiali, il report storico ne indica 866. Un elemento può generare sia pittogramma-assente sia simbolo-non-risolto. Ricostruisci i conteggi per documento, pagina, elemento e codice. Verifica anche le attribuzioni, la stampa e la qualità pedagogica con persone competenti. Non dedurre l'efficacia dalla sola validità tecnica.

## 2. Confronto obbligatorio

Per ogni riga seguente produci una matrice con evidenza file e funzione, capacità reale, limite osservato, cambiamento visivo, comportamento, comando editor esistente o da progettare, metodo CLI e tool MCP, formato persistito, fallback e test di accettazione. Segnala esplicitamente le proposte prive di implementazione.

| Dove verificare | Da dove partire | Direzione da progettare |
|---|---|---|
| src/lib/components/LibraryBrowser.svelte | Categorie, sottocategorie, filtri, preferiti, recenti, apertura e aggiornamenti | Ricerca per attività e obiettivo, filtri rimovibili, risultati con anteprime leggibili, confronto di varianti e ritorno alla stessa posizione |
| DeveloperLibrary.svelte e src-tauri/src/dev_library.rs | Apertura, anteprima iniziale, aggiunta, sostituzione, salvataggio, eliminazione | Spazio editoriale nell'editor con stato bozza, differenze pagina per pagina, prova Utilizzatore e verifica prepubblicazione |
| src-tauri/src/library_packages.rs e universal.rs | Categoria usata per raggruppare e sostituire le copie installate | Identità di pacchetto indipendente dalla tassonomia, riferimenti stabili e migrazione reversibile |
| UniversalEditor.svelte, SidePanel.svelte, src/app.css | Pagine flow, absolute, grid, griglie, celle, ancoraggi, snap, stili, annullamento | Selezione multipla, distribuzione, componenti riutilizzabili, stili per ruolo, eccezioni locali, controllo di overflow e contrasto |
| src-tauri/src/universal.rs, commands.rs e universal_build.rs | DocumentCommand, apply_transaction, rendering e salvataggio | Stesso risultato tra tela, anteprima, modalità d'uso e stampa. Analizza le differenze del renderer locale e dei formati di esportazione |
| src-tauri/src/automation, dev_design.rs, bin/caa-cli.rs e bin/caa-mcp.rs | Transazioni su progetti e prova grafica di una pagina con design_preview/design_apply | Estendere la proposta verificabile a struttura, celle, azioni, metadati e pacchetti, con revisione e ripristino |
| src-tauri/src/library_quality.rs e scripts/ | Controlli automatici e generatori storici | Censire le scritture parallele, ritirarle o convertirle in client dell'editor. Verificare che scritture generiche e importazioni non aggirino i controlli |

## 3. Progetto grafico e funzionale

Disegna in testo tre viste collegate, con varianti desktop, tablet e schermo stretto al 200% di zoom. Specifica gerarchia, dimensioni, spazi, tipografia, colori e stati, con esempi di etichette italiane.

1. Libreria. Cerca “preparare lo zaino”, restringi a “stampabile”, confronta due livelli di supporto, valuta una scheda e torna ai risultati. Mostra cosa succede senza rete, senza risultati, con anteprima assente e con una copia personale.
2. Pacchetto. Copertina sobria, obiettivi, cosa contiene, prerequisiti, tempi, varianti, materiali correlati, crediti, versione e differenze rispetto alla copia locale. Separa “Usa”, “Personalizza una copia”, “Aggiorna” e “Modifica originale” in base al ruolo.
3. Editor. Area centrale libera, navigatore pagine, ispettore contestuale ripiegabile, modalità semplificata e avanzata. Mostra prima e dopo per una tavola, un'agenda e un foglio da ritagliare. Simula modifica, prova, annullamento e ritorno al catalogo. Il Ribbon raccoglie i gruppi eccedenti in “Gruppi (n)” per categoria.

Proponi una grammatica visiva modificabile per titolo, consegna, pittogramma, risposta, navigazione e area di taglio. Includi preset stampa economica, contrasto elevato e bassa densità. Conserva codici cromatici scelti, posizione dei simboli e memoria motoria. La propagazione mostra destinatari, eccezioni e conflitti prima dell'applicazione. Prevedi un unico annullamento per lotto e scelte manuali protette. Valuta griglie adattabili, varianti con meno distrattori, guida passo passo, lettura vocale, collegamenti tra pagine, alternative al trascinamento e prova delle azioni senza modificare il documento.

Per ogni azione descrivi tastiera, puntatore/tocco, scansione o voce dove disponibile, ordine del focus, ritorno dopo dialoghi e annunci di stato. Obiettivo di progetto di 44×44 CSS px per i principali bersagli tattili. Icona più testo, nessun significato affidato solo al colore. Verifica movimento ridotto, stampa in scala di grigi e perdita di rete. Prevedi sessioni con utilizzatori CAA e persone di supporto, senza attribuire loro preferenze non osservate.

## 4. Pacchetti e migrazione

Confronta almeno due modelli con gli stessi criteri di reperibilità, duplicazione, aggiornamento, costo offline e compatibilità. Raccomandane uno. Progetta pacchetto → percorso didattico → famiglia → variante → documento, con tag trasversali e riferimenti invece di duplicati. Mostra un esempio completo di contratto dati vNext, dichiarato illustrativo e non da scrivere a mano, e la mappa dai nove ID attuali. Includi ID immutabili, alias e ritiri, lingua, livello di supporto, obiettivo, contesto, modalità d'uso, stampa, dipendenze, autore, fonte, licenza, vincoli, versione minima del motore e impronte degli asset.

Specifica come l'editor modifica e valida anche metadati, ordinamento, appartenenza e copertine. Descrivi generazione di indici e anteprime, versionamento, aggiornamento selettivo, coesistenza di copie personali, rollback e gestione di installazioni interrotte, conflitti, spazio insufficiente e riferimenti orfani. Proteggi file legacy, ID pagina, azioni, preferiti e recenti. Nessun aggiornamento silenzioso delle copie personalizzate. Mantieni offline le funzioni essenziali senza GPU, con misure su 4 GB. Conserva CC BY-NC-SA 4.0, crediti ARASAAC e Sergio Palao, fonti e vincoli dei singoli simboli. Nessun catalogo esterno nel repository.

## 5. Consegna e prove

Consegna una sintesi decisionale, la matrice, le tre viste, il contratto, un diagramma del flusso e un backlog ordinato P0/P1/P2. Per ogni attività indica dipendenze, responsabile per ruolo, file, stima a intervallo con ipotesi, rischio, test, metrica, condizione di arresto e ripristino. Dettaglia le prime cinque attività come ticket pronti. Evidenzia le decisioni da sottoporre al committente.

Ordina il lavoro per dipendenze. Prima protezioni e parità GUI/CLI/MCP, poi piloti, quindi migrazione per lotti dei 350 documenti. Prevedi almeno un pilota per pacchetto e un secondo caso complesso per CAA. Mostra una prova ripetibile su copia con dev.library.open, design_preview, revisione umana, design_apply, riapertura e confronto. Distingui dry_run da rendering. Specifica i test negativi per lock, revisione scaduta, crediti persi, modifiche concorrenti ed errore tra salvataggio e anteprima. La coppia grafica corrente non gestisce transazioni intero pacchetto.

Per ogni lotto richiedi zero perdite di asset, attribuzioni, scelte manuali o collegamenti, zero nuovi errori, motivazione degli avvisi residui, controllo visivo e stampa, prova di ripristino. Misura tempo per trovare e personalizzare, azioni necessarie, errori, RAM, latenza e dimensione del pacchetto. Distingui baseline osservata, traguardo proposto ed esito effettivo. Chiudi con verifiche eseguite, limiti e ordine di ripresa. Aggiorna Contesto.md solo localmente.
