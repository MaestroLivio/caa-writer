# CAA Writer · Piano di miglioramento

27 dicembre 2026 · Proposta per la discussione · Base 0.18.1, commit `a78b03e95d91330d09145d0626bc2ff95d6054dd`

[Ricognizione e risultati delle prove](RICOGNIZIONE_0_18_1.md) · [Mandato del piano](PROMPT_PIANO_MIGLIORAMENTO.md)

## 1. Decisione per la prossima versione

**Obiettivo:** chi prepara un materiale deve poter interrompere il lavoro, riaprire l'ultima copia valida e ritrovare testo, simboli scelti e attribuzioni. Chi aggiorna il programma deve poter continuare a usare la versione installata se il download fallisce.

Propongo di bloccare la prossima pubblicazione se l'app apre installer di autenticità incerta (R01), se un errore può lasciare un documento incompleto presentato come salvato (R02) o se mancano le attribuzioni necessarie nei materiali distribuiti (R03). L'alternativa temporanea per R01 è disabilitare l'apertura automatica; per R03 è escludere dalla distribuzione i materiali irrisolti, previa approvazione. Nessuna rimozione dalle librerie degli utenti.

**Google Drive (R07) è P1, seconda fase.** È la prima estensione funzionale proposta. Portare un profilo da un computer all'altro ha valore immediato per chi prepara materiali a casa e li usa a scuola. Prima occorre garantire che un salvataggio incompleto non si propaghi agli altri dispositivi. Si può progettare subito il flusso con dati fittizi. La pubblicazione delle correzioni locali resta indipendente dall'attivazione di Google.

**Decisioni del titolare prima di impegnare lo sviluppo**

1. Confermare i tre blocchi di pubblicazione, il responsabile della firma e chi approva le attribuzioni. Nessuna modifica di licenza prevista.
2. Approvare il primo avvio senza download obbligatori, specificando cosa deve funzionare con un repertorio vuoto e quali risorse distribuire.
3. Confermare il primo rilascio Drive su macOS Apple Silicon e Windows x64, il responsabile del progetto Google, le regole per dispositivi condivisi e chi può autorizzare il trasferimento di dati personali. Android e PWA conservano il loro perimetro corrente.
4. Confermare quali materiali personali trasferire, quando eliminare le copie remote e per quanto tempo conservare le versioni. Proposta iniziale: nessuna eliminazione remota automatica.

## 2. Attività pronte per essere suddivise in issue

**Legenda:** E = verificato in esecuzione nella ricognizione del 26 dicembre; S = riscontro nei sorgenti; I = ipotesi da provare; D = decisione proposta. Le stime sono giornate-persona di sviluppo e verifica, escluse attese esterne. M = incertezza media, A = alta. I percorsi Rust sono relativi a `src-tauri/src/`. Per lo stato delle attività avviate consultare le [schede operative](PRIME_CINQUE_ATTIVITA.md).

| ID e stima | Evidenza e rischio | Intervento minimo e dipendenze | Prova di accettazione | Migrazione e ripristino |
|---|---|---|---|---|
| R01 P0 · 4–8 M | S `downloads.rs:193–249`: apertura dell'installer dopo il download. Rischio di installare un pacchetto errato. | Verificare provenienza, versione, piattaforma e integrità prima dell'apertura; collegare la verifica al processo di release. Dipende dalla scelta del firmatario. | Automatica: file incompleto, firma non valida e piattaforma diversa non avviano nulla. Manuale: aggiornamento valido su Mac e Windows. | Nessuna migrazione; disattivare l'apertura automatica al primo errore di verifica. |
| R02 P0 · 5–9 A | S `export/caadoc.rs:110,246–260`, `commands.rs:735–781`: alcuni errori diventano avvisi. I perdita effettiva da riprodurre. | Distinguere voci obbligatorie e facoltative, scrivere in temporaneo univoco, validare prima della sostituzione. Estendere agli export. Indipendente. | Automatica: simulare errore di scrittura, spazio esaurito e interruzione. Il file precedente deve riaprirsi invariato; la GUI mantiene lo stato da salvare. | Conservare il formato; su versioni future impedire sovrascrittura. Prove su copie di documenti precedenti. |
| R03 P0 · 4–10 A | E 350 archivi con `licenses.json` vuoto, 762 nomi ARASAAC distinti. Rischio di perdere i crediti in distribuzione. | Censire autore, fonte, licenza e vincoli per risorsa; correggere generatori, `resources/library/` ed export. Dipende dalla verifica delle fonti. | Automatica: ogni asset distribuito è associato a una fonte verificata. Manuale: crediti leggibili su un campione per ciascuna delle nove categorie e formato. | Rigenerare in una directory separata; mantenere l'inventario precedente e ripubblicare solo materiali approvati. |
| R04 P1 · 3–6 M | E CLI pulita: 0 simboli. S `src/App.svelte:842–926`, `FirstRunPackages.svelte:24–104`. I ostacolo al primo uso. | Separare ingresso nell'editor e download; mostrare dimensioni, funzioni disponibili e ripresa. Dipende dalla decisione 2. | Manuale: senza rete, scrivere, salvare, riaprire e stampare; spiegare l'assenza di suggerimenti. Riavvio senza ripetere una scelta già registrata. | Preferenza di avvio aggiuntiva; conservare risorse installate e consentire di riaprire la procedura. |
| R05 P1 · 6–12 A | S `index.html:5–8`, `SettingsDialog.svelte:288–330`; E 57 avvisi, da classificare. I difficoltà di accesso nei flussi principali. | Ripristinare zoom, focus e ritorno al comando, alternative ai gesti e annunci di errore in editor, Ribbon e comunicatore. Indipendente. | Manuale: completare i compiti della matrice a tastiera, touch e zoom 200%; «Gruppi (n)» raggiungibile senza scorrimento orizzontale del Ribbon. | Nessuna migrazione; mantenere i preset e correggere un pannello alla volta. |
| R06 P1 · 2–4 M | S `.github/workflows/build.yml:45–53`, `tests/semantic_corpus.rs:89–110` in `src-tauri/`. E due ritorni anticipati conteggiati come `ok`. | Aggiungere prove frontend e distinguere test eseguiti, saltati e falliti nei workflow build, Pages e release. Avviare in fase 1 come supporto ai P0. | Automatica: una prova fallita blocca la pubblicazione; senza risorse il rapporto dichiara il motivo e omette la metrica. | Nessun dato migrato; se la CI è indisponibile richiedere evidenza manuale equivalente prima del rilascio. |
| R07a P1 · 4–8 A | D collegamento Google facoltativo. S `profiles.rs:19–42,167–257`. Rischio di associare il profilo sbagliato. | In `ProfileManager.svelte`, `ProfileSetup.svelte` e servizio Rust dedicato, aggiungere consenso, accesso, scelta profilo e scollegamento. Decisioni 3–4. | Manuale: annullare prima del consenso non carica dati; due profili nello stesso account restano separati. | Associazione locale facoltativa, disattivata per i profili esistenti. Scollegamento senza cancellazione dei documenti. |
| R07b P1 · 7–13 A | D documenti e preferenze su più computer. I divergenza fra impostazioni locali e portabili. | Implementare il trasferimento descritto sotto, con coda persistente in `database/` e stato in `src/App.svelte`. Dipende da R02, R03 e R07a. | Automatica e manuale: prova A → B → A superata; riavvio a metà trasferimento senza duplicati. | Schema versionato aggiuntivo; copia locale prima dell'importazione, ripristinabile senza rete. |
| R07c P1 · 5–10 A | I modifiche concorrenti, revoca o quota esaurita possono nascondere lavoro non trasferito. | Conservare revisioni e copie in conflitto, riprovare solo operazioni valide, gestire cambio profilo. Dipende da R07b e R05 per i dialoghi. | Automatica e manuale: superare tutti i casi della sezione 3. Nessun caricamento verso un account diverso dopo un cambio. | Interruttore per sospendere il servizio; mantenere file, coda e revisioni separati per profilo. |
| R08 P1 · 4–8 A | S `database/mod.rs:1053`, `automation/`, `bin/caa-cli.rs:35`, `bin/caa-mcp.rs:33`. I cache residua e accessi troppo ampi. | Distinguere cronologia e cache, esplicitare invii ai provider, rivedere ambiti dei comandi nativi, CLI, MCP e bridge. Prima della prova Drive con account reali. | Automatica: cancellazione verificata su dati fittizi, nessuna modifica in lettura, nessun accesso tra profili. Manuale: nessun testo o token nei log. | Conservare compatibilità dei comandi documentati; limitare il trasporto opzionale se falliscono i controlli. |
| R09 P1 · 4–7 M | S `engine.rs:797–826`, `universal.rs`, `CaaEditor.svelte`. I una parola ripetuta può spostare la scelta manuale. | Testare identità dell'unità nei diversi editor, annullamento, incolla, griglie e risposte tardive. Dipende da R02. | Automatica: aggiungere una terza occorrenza prima di due già distinte, annullare, riaprire; simboli bloccati, link e testo invariati. | Prima test senza cambi di formato; se serve una conversione, conservare l'originale e verificare la riapertura. |
| R10 P1 · 4–8 A | S `downloads.rs:164–167`, `library_packages.rs:367,627`, `scripts/fetch_llama.py`. I pacchetto incompleto o versione inattesa. | Applicare la politica R01 a runtime, Piper, voci e libreria; fissare revisioni e verificare prima dell'attivazione. | Automatica: download interrotto o non valido lascia attiva la versione precedente. Manuale: voce di sistema utilizzabile se disponibile. | Installazione affiancata e ripristino della revisione valida. |
| R11 P1 · 3–6 M | S `public/sw.js`, `src/main.ts`. I aggiornamento PWA con bozza aperta. | Separare cache per versione e percorso; esplicitare stato della bozza e disponibilità offline. Dipende da R06. | Manuale: due pubblicazioni, riapertura offline dopo primo caricamento, nessuna perdita di bozza o interferenza con altre app. | Conservare la bozza prima del cambio versione; tornare alla precedente shell compatibile. |
| R12 P2 · 5–10 A | E corpus e servizio reale non misurati. S `engine.rs:644–665`, `decision/`, `ai_engine/`, `voice.rs`. | Misurare lessico, Horizon, GGUF e voce separatamente. Provare annullamento, errori, memoria e diagnostica. Dipende da R06 e disponibilità locale delle risorse. | Rapporto ripetibile con copertura, precisione, astensioni, latenza e RAM. Manuale: testo italiano con numeri, interruzione lettura e ripresa. | Mantenere fallback locale; ripristinare versione e soglie precedenti se peggiorano i risultati. |
| R13 P2 · 4–8 M | S `src/App.svelte`, `SidePanel.svelte`, `docs/MCP.md`; E 110 operazioni documentate. Rischio di regressioni e guide obsolete. | Estrarre per primo il coordinamento dei salvataggi dopo R02 e R09. Generare conteggi da catalogo e corpus; aggiornare manuale, tutorial, piattaforme e limiti. | Automatica: prove dei flussi invariate e controllo catalogo superato. Manuale: seguire la guida da installazione pulita. | Nessun cambio pubblico; separare ogni estrazione in una modifica reversibile. |

## 3. Google Drive: esperienza e dati

**Computer A.** In Profili → Collega Google Drive, mostrare cosa verrà trasferito, dove resteranno le copie e chi potrà accedervi. Dopo l'accesso con Google, confermare account, profilo e documenti da includere. Proporre la sincronizzazione automatica dei nuovi salvataggi del profilo collegato. Per i file precedenti o esterni chiedere una selezione esplicita. Nessuna scansione indiscriminata del computer.

**Computer B.** Accedere allo stesso account e scegliere «Recupera profilo». Mostrare nome, ultima modifica e numero di documenti. Distinguere profili omonimi tramite identificatori stabili. In presenza di un profilo locale omonimo, importare separatamente. Scaricare e validare prima di attivare la copia; segnalare eventuali risorse mancanti.

| Trasferire dopo consenso | Conservare sul dispositivo |
|---|---|
| Documenti `.caadoc` con asset, licenze, blocchi e scelte manuali; assegnazioni di schede con riferimenti portabili | Percorsi assoluti, stampanti, finestre, cache, cronologia di ricerca, log e database completo |
| Nome, tema, livello editor, preferenze di accessibilità, navigazione e voce compatibili | Credenziali, PIN, autorizzazioni locali, binari, modelli e voci installate |
| Simboli personali necessari ai materiali selezionati, dopo verifica delle condizioni di utilizzo | Intere raccolte personali, foto esterne e file di altri profili, salvo futura scelta esplicita |

**Regole di sincronizzazione proposte**

- Salvare localmente prima di accodare il trasferimento. Mostrare separatamente «Salvato su questo computer», «In attesa di sincronizzazione» e «Sincronizzato alle …». Una modifica remota non deve sostituire un documento aperto con modifiche locali.
- Registrare per ogni elemento account, profilo, identificatore, revisione di partenza e stato. Confrontare le revisioni prima di pubblicare. Se divergono, conservare entrambe le copie e consentire confronto e scelta. Per le preferenze unire solo campi distinti; chiedere conferma sullo stesso campo. Evitare decisioni basate solo sull'orologio.
- Usare i permessi minimi necessari e il deposito sicuro del sistema per le credenziali. Sospendere la coda alla revoca o allo scollegamento, rimuovere le credenziali dell'associazione quando non più utilizzate e impedire nuovi trasferimenti senza autorizzazione. Spiegare che le copie rimangono su Drive e sul computer condiviso.
- Rendere esplicita la differenza tra rimozione locale, scollegamento ed eliminazione remota. Rinviare cancellazioni automatiche, collaborazione in tempo reale e condivisione tra account.

**Prove obbligatorie prima dell'attivazione**, con account di prova autorizzati e documenti fittizi:

1. **A → B → A:** su A salvare una scheda con pittogramma bloccato, attribuzione e tema modificato. Recuperarla su B, controllare i tre dati, modificare il testo e ritrovarlo su A senza copie manuali.
2. **Conflitto:** modificare lo stesso file e la stessa preferenza su entrambi i computer offline. Ricollegarli nei due ordini, verificare entrambe le versioni e risolvere esplicitamente.
3. **Ripresa:** interrompere il trasferimento, riavviare, simulare quota esaurita e accesso revocato. Il file locale resta leggibile; dopo il ripristino si completa una sola copia valida.
4. **Isolamento:** alternare due profili dello stesso account e poi due account. Scollegare con coda pendente. Nessun dato compare nel profilo sbagliato e nessuna operazione riparte sotto un altro account.
5. **Solo locale:** rifiutare il collegamento. Verificare apertura, modifica, salvataggio e stampa offline, senza richieste a Google per la sincronizzazione.

## 4. Sequenza e prime cinque attività

| Fase | Lavori in parallelo | Condizione per procedere |
|---|---|---|
| 1 · Protezione dati e distribuzione | R01, R02, R03 e R06. In parallelo definire i dati portabili R07a e i casi di prova R08. | Tre P0 chiusi o percorso interessato escluso con approvazione. CI capace di segnalare prove saltate. Nessun trasferimento reale prima delle verifiche su file e consenso. |
| 2 · Accesso e affidabilità dei flussi | R04, R05, R08–R11. Drive procede R07a → R07b → R07c, inizialmente con dati sintetici e servizio simulato. | Flussi locali superati sulle piattaforme previste. Per attivare Drive occorrono anche R08 e le cinque prove su due computer. Se falliscono, distribuire solo le funzioni locali verificate. |
| 3 · Qualità e manutenibilità | R12 e R13 dopo la stabilizzazione dei flussi. | Confronti ripetibili, documentazione allineata e nessuna regressione sui documenti. Rinviare altre piattaforme Drive e riscritture estese. |

**Prime cinque issue da aprire**, in ordine di avvio:

[Schede operative, casi di prova e inventario iniziale degli asset](PRIME_CINQUE_ATTIVITA.md)

1. **R02 · Backend:** creare un documento campione, provocare un errore controllato nella scrittura di una voce obbligatoria e verificare la copia precedente.
2. **R01 · Distribuzione:** separare download e apertura; aggiungere una prova che registri zero tentativi di apertura in assenza di verifica.
3. **R03 · Contenuti:** produrre un elenco per archivio e asset con fonte, autore, licenza e dati mancanti, senza modificare gli originali.
4. **R06 · CI:** far eseguire i test frontend e rendere visibili i due casi Rust privi di risorse.
5. **R07a · Prodotto e sviluppo:** approvare la tabella dei dati portabili e simulare collegamento, recupero e scollegamento di due profili omonimi.

## 5. Matrice di verifica

Sono piattaforme distribuite nella 0.18.1. Linux e macOS Intel restano verifiche esplorative fuori dai criteri di rilascio. Tutte le prove sotto sono **da eseguire** sulla versione candidata. Per ogni prova registrare versione, dispositivo, esito, evidenza e causa di eventuale esclusione.

| Prova | macOS Apple Silicon | Windows x64, anche 4 GB senza GPU dedicata | Android | PWA |
|---|---|---|---|---|
| Primo uso e rete | Installazione pulita offline, pacchetto interrotto | Anche prerequisiti di installazione, spazio e RAM | Prima apertura, sospensione e ripresa | Primo accesso senza rete e limite dichiarato; riapertura offline dopo caricamento |
| Documento precedente | Aprire, modificare, annullare, salvare e riaprire | Stesso flusso e file già aperto altrove | Ripresa dopo cambio app e selezione file | Controllare bozza, riapertura ed esportazione disponibile |
| Accessibilità | Tastiera, VoiceOver, zoom 200% | Tastiera, NVDA, zoom 200% | Touch, TalkBack, orientamento, tastiera esterna | Tastiera, zoom, touch e lettore di schermo nel browser |
| Stampa e formati | A4, PDF, LibreOffice | A4, Office e LibreOffice | Stampa o condivisione disponibile | Anteprima browser e stampa |
| Aggiornamento | Verifica installer e riapertura | Verifica installer e ripristino | Firma APK, aggiornamento conservando i dati | Cambio versione con bozza aperta |
| Drive | Computer A e poi B | Computer B e poi A | Fuori dal primo rilascio Drive | Fuori dal primo rilascio Drive |

**Sessione con utenti CAA:** coinvolgere almeno una persona che usa il comunicatore e una che prepara materiali, con consenso e modalità di comunicazione preferite. Con una scheda fittizia, chiedere di scegliere un simbolo, correggere una frase, farla leggere e ritrovare il lavoro dopo la riapertura. Annotare passaggi che richiedono aiuto e ostacoli, senza registrare dati personali. Correggere e riprovare ogni blocco prima di dichiarare il flusso accessibile.

## 6. Misure e obiettivi proposti

Le misure storiche riguardano il checkout indicato. Gli obiettivi sono criteri proposti per la versione candidata. Ripetere le prove con dati sintetici, stessa macchina e stessi documenti; registrare separatamente configurazioni con e senza modelli.

| Indicatore | Punto di partenza | Metodo e obiettivo |
|---|---|---|
| Persistenza | 11/11 prove documenti universali; errori di scrittura da misurare | Eseguire `cargo test --locked --test universal_documents` in `src-tauri/` e i casi R02. Zero perdite o falsi successi nei casi definiti. |
| Attribuzioni | 350/350 archivi con elenco licenze vuoto | Percorrere `resources/library/manifest.json`, aprire ogni ZIP, confrontare asset e `licenses.json`, deduplicare per nome e controllare le fonti. Obiettivo: zero asset distribuiti senza provenienza verificata. |
| Apertura e digitazione | Da misurare | Su documenti da 1 e 20 pagine, 30 aperture a freddo e a caldo e 200 input per configurazione. Misurare il 95° percentile fino alla visualizzazione. Proposta: digitazione entro 100 ms e apertura senza regressione superiore al 10% rispetto alla base. |
| RAM e ingombro | Da misurare sugli installer | Misurare picco dei processi e spazio prima e dopo installazione e pacchetti. Su Windows 4 GB completare il flusso locale senza arresti; motivare aumenti di spazio oltre il 10%. |
| Qualità semantica | Da misurare; 311 frasi nel corpus lessicale della ricognizione | Fissare corpus, catalogo, modello e versione. Riportare suggerimenti corretti/suggerimenti emessi, unità coperte/unità attese e astensioni. Nessun calo di precisione o copertura a parità di dati senza revisione. Zero scelte bloccate sovrascritte. |
| Accessibilità | 57 avvisi Svelte in 15 file; esiti con utenti da misurare | `npm run check` e sessioni della matrice. Classificare gli avvisi; zero impedimenti nei compiti essenziali, nessun nuovo avviso senza valutazione. |
| Sincronizzazione | Funzione proposta, da misurare | Ripetere i cinque scenari con ruoli A/B invertiti. Tutti superati, zero perdite, duplicati involontari o trasferimenti tra profili. |
| Verifiche automatiche | 75/75 frontend; Rust senza ONNX: 359 `ok`, inclusi due ritorni anticipati, 0 falliti, 1 ignorato | `npm run test:frontend`, `npm run build`, `npm run build:web`, `cargo test --locked --all-targets` e variante ONNX separata. Registrare prerequisiti mancanti; nessun controllo obbligatorio saltato. |

## 7. Checklist di rilascio

- [ ] R01: soltanto installer autenticati vengono aperti, oppure apertura automatica disattivata.
- [ ] R02 e R09: copie precedenti leggibili, scelte manuali preservate, errori chiaramente segnalati.
- [ ] R03: inventario approvato e attribuzioni verificabili nei materiali e negli export distribuiti.
- [ ] Build e test richiesti superati; per ogni prova saltata sono noti motivo, responsabile e impatto. Una prova obbligatoria assente blocca il relativo rilascio.
- [ ] Matrice eseguita per le funzioni distribuite, comprese installazione, aggiornamento, accessibilità, stampa e ripristino. Ogni limite residuo è dichiarato.
- [ ] Privacy: consenso, separazione profili, diagnostica e cancellazione controllati con dati sintetici.
- [ ] Se Drive è incluso: approvazioni ottenute e cinque scenari superati su macOS e Windows. Altrimenti collegamento non offerto e nessun caricamento.
- [ ] Manuali, note di versione e procedura di ritorno alla versione precedente verificati su una copia di prova.
