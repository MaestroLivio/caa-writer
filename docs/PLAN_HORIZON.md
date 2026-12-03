# Piano Horizon — qualità, integrazione ed efficienza

**Decisione di prodotto:** Horizon resta obbligatorio al primo avvio. Il modello si
carica in memoria al primo uso e funziona offline dopo l'installazione. Se il runtime
non è disponibile o l'inferenza fallisce, l'editor conserva il risultato lessicale.
Un eventuale successore sostituirà Horizon nello stesso pacchetto obbligatorio:
l'installazione ordinaria non deve scaricare o tenere attivi entrambi.

## Evidenze disponibili

- La scelta iniziale di `Engine::symbolize` viene dal lessico, dalle regole e dal
  database. Horizon interviene a valle sui candidati esistenti: può riordinarli,
  suggerire un'alternativa e, negli editor, cambiare il simbolo. Gli altri task
  passano dal `DecisionEngine`; il modello non genera pittogrammi.
- `App.svelte` e `CaaEditor.svelte` pianificavano il riordino per la stessa
  analisi, con una terza implementazione sequenziale in `UniversalEditor`.
  Nella 0.17.0 resta un solo scheduler in `CaaEditor.svelte`; `App.svelte` è
  stato rimosso e la composizione di frase applica le stesse regole con un
  limite di sei unità.
- Nei tre percorsi automatici il frontend può usare `selected_candidate_id` anche
  con azione `suggest`. La chiave degli editor non include il contesto della frase;
  usare l'indice della frase come revisione non permette di riconoscere una
  risposta diventata obsoleta dopo una modifica.
- Misure già eseguite su `caa-cli` 0.16.9, release macOS arm64 con ONNX: circa
  **303 MB** di file; picco RSS del processo **37 MB** per il comando di stato,
  **779 MB** per una classificazione a freddo e **781 MB** sul corpus. La differenza
  tra comandi non misura isolatamente la memoria attribuibile al modello.
  Una prima richiesta ha registrato **1.083 ms** come latenza interna e **2.439 ms**
  di parete, avvio CLI incluso. Medie su 120 casi per taglia, primo caso a freddo
  incluso: **41,6 / 76,7 / 136,8 / 211,7 ms** con **2 / 4 / 8 / 12** candidati.
  Questi dati non descrivono l'avvio dell'app né la latenza effettiva dell'editor.
- Sul corpus sintetico di 649 casi, che include calibrazione e validazione:
  **147 risposte corrette, 17 errate e 485 astensioni**. Il **35/35** di
  disambiguazione riguarda il sistema ibrido con due candidati, non il contributo
  isolato di Horizon. Azione interattiva (16/21) e layout (19/24) meritano un
  confronto; le 70 astensioni su 70 di `board_category` non giustificano ampliare
  quel flusso automatico. Il corpus non misura cinque dei 15 task supportati.

## 1-bis. Horizon Large: decisione e misure (3 dicembre 2026)

La decisione di prodotto è sostituire Horizon Small con **Horizon Large**
(`Horizon-Labs/multilingual-zeroshot-large`, XLM-RoBERTa-large, 568M,
Apache-2.0) nello stesso pacchetto obbligatorio. Il download passa da circa
302 MB a circa 1,5 GB; l'installazione rimuove i pesi del modello precedente.

Misure reali con build release macOS arm64 e feature `onnx`, corpus di 649 casi.
Horizon Large è stato valutato due volte: con le soglie calibrate su Small e,
dopo la ricalibrazione, con le proprie.

| Grandezza | Horizon Small | Large, soglie Small | Large, soglie ricalibrate |
|---|---|---|---|
| Pesi quantizzati | 268.409.234 byte | 1.478.507.418 byte | 1.478.507.418 byte |
| Risposte corrette | 147 / 649 (22,65%) | 155 / 649 (23,88%) | **308 / 649 (47,46%)** |
| Errori | 17 | 9 | 52 |
| Astensioni | 485 | 485 | 289 |
| Copertura | 25,27% | 25,27% | **55,47%** |
| Precisione sui suggeriti | 89,6% | 94,5% | 85,6% |
| Latenza media per caso | 109,6 ms | 680,75 ms | 658,67 ms |
| Holdout (196 casi) | 26,0% / 92,2% | 21,9% / 97,7% | **51,5% / 88,1%** |
| Disambiguazione pittogrammi | 35/35 | 35/35 | 35/35 |
| RSS con sessione attiva | ~779 MB | ~1,7–2,0 GB | ~1,7–2,0 GB |

La lezione è che **le soglie contano più del modello**: applicando a Large i
margini tarati su Small, il modello grande sembrava inutile (+8 risposte). Con
la calibrazione eseguita su Large (451 campioni di calibrazione, verifica su
196 casi holdout) l'accuratezza passa a 47,46% e la copertura al 55,47%, con una
precisione dell'88,1% sui suggerimenti. Il task usato in automatico dall'editor
(disambiguazione) resta 35/35 per entrambi. Large costa circa cinque volte lo
spazio, sei volte la latenza e più del doppio della RAM: resta una scelta
esplicita di prodotto, ma ora è anche sostenuta da misure favorevoli.

Soglie: margine globale 0,12 per suggerire e 0,44 per applicare; per task
`board_category` 0,12, `semantic_category` 0,42, `learning_objective` 0,41,
`communication_intent` 0,01, e così via. `pictogram_disambiguation` conserva
un margine di applicazione di 0,20, sopra lo 0,01 misurato, perché è l'unico
flusso che modifica da solo il documento. Dettagli in
`docs/DECISION_ENGINE.md` §5 e §7 e in `resources/decision/calibration.json`.

### 1-ter. Altri usi del modello valutati (3 dicembre 2026)

Con le soglie ricalibrate il modello è abbastanza affidabile per ampliarne
l'uso. Sono stati valutati questi usi:

| Uso | Decisione | Motivo |
|---|---|---|
| Revisione semantica del documento su richiesta | **Implementato** | Ribbon «Revisione > Semantica > Verifica simboli»: esamina fino a 12 unità, elenca i suggerimenti con il margine, non modifica nulla. Usa il tempo dell'utente, non quello della digitazione. |
| Scelta del simbolo durante la simbolizzazione | **Rimandato** | Una chiamata da ~0,7 s per parola renderebbe l'analisi inutilizzabile; il rerank successivo ottiene lo stesso risultato in background. |
| Applicazione automatica estesa a tutti i task | **Rifiutato** | Violerebbe «l'IA propone, non decide» e la precisione per task non è uniforme. |
| Rerank dei risultati ARASAAC online | **Rimandato** | I risultati arrivano dopo la ricerca e manca una frase di contesto affidabile; il guadagno non è misurato. |
| Deduplica semantica dei simboli personali | **Rimandato** | Servono coppie annotate per misurare falsi positivi; con il corpus attuale non è verificabile. |
| Predizione del prossimo pittogramma nel comunicatore | **Rifiutato** | Il modello è NLI, non un modello di linguaggio: non è addestrato a completare sequenze e produrrebbe suggerimenti non verificabili. |
| Etichettatura automatica all'importazione | **Già coperta** | `content_cataloguing`, `learning_objective` ed `exercise_type` sono già disponibili su richiesta nel browser della libreria. |

La revisione su richiesta è l'unico uso nuovo applicato in questa release; gli
altri restano dichiarati come non implementati, non simulati.

## 1. Correttezza e integrazione

1. Applicare automaticamente solo `decision.action == "apply"`; mostrare `suggest`
   nel pannello. Prima di applicare, verificare documento, revisione, occorrenza,
   contesto, candidati e preferenze correnti. Una risposta tardiva non può
   sovrascrivere una scelta manuale, un blocco o un'unità nascosta.
2. Tenere un solo scheduler per la digitazione e condividere la costruzione delle
   richieste con la composizione di frasi. Usare l'identità stabile `unit_key`
   per l'occorrenza, una revisione per scartare risposte obsolete e una firma di
   frase e candidati per riconoscere quando ripetere una valutazione. Calcolare
   l'intervallo Unicode della vera occorrenza, comprese parole ripetute e MWE.
3. Lasciare la scelta lessicale subito visibile. Dare priorità alle azioni
   esplicite; cancellare il lavoro obsoleto e fissare il budget del lavoro in
   background dopo aver osservato il flusso. Allineare il testo del primo avvio
   e `docs/DECISION_ENGINE.md` al ruolo effettivo e alla politica di confidenza.
4. Estendere la diagnostica locale senza registrare testo utente: distinguere
   unità eleggibili, richieste, cache hit, chiamate ONNX, cancellazioni,
   astensioni, suggerimenti, applicazioni effettive e scarti per revisione.
   Gli esiti dell'applicazione si contano nell'editor. Separare tempi di coda,
   caricamento e inferenza dai tempi percepiti nell'interfaccia.

**Verifica:** nei percorsi Creator, Utente e composizione frase, un suggerimento
non cambia il documento; una risposta obsoleta viene scartata; lo stesso token
non è pianificato due volte per lo stesso contesto e viene rivalutato se il
contesto cambia. Includere scelte manuali, omonimi e MWE già coperti dalla 0.16.9.

## 2. Valore aggiunto e confronto con un modello migliore

Costruire un insieme di validazione italiano con i candidati davvero prodotti
dall'editor. Includere frasi ambigue e non ambigue, più rappresentazioni dello
stesso concetto, omonimi senza indizi lessicali già codificati e casi in cui il
concetto corretto manca. Separare calibrazione e verifica per gruppi di frasi
simili; far controllare le annotazioni da chi usa o cura materiali CAA.

Confrontare sullo stesso insieme:

| Variante | Domanda |
|---|---|
| Simbolizzazione lessicale di produzione | Quanto risolve già l'editor, con il catalogo e le preferenze correnti? |
| Horizon con regole, poi Horizon senza le regole del `DecisionEngine` | Il modello corregge errori che rimangono dopo il lessico, o il risultato dipende dagli omonimi già codificati? |
| Un NLI multilingue alternativo, ad esempio un candidato della famiglia mDeBERTa addestrato su XNLI | Un sostituto generalista migliora i casi italiani e mantiene i task consultivi utili? |
| Un piccolo modello addestrato a scegliere il significato CAA nel contesto | Un modello specializzato migliora di più il flusso principale con un costo sostenibile? Dipende dalla disponibilità di esempi annotati. |

Partire da **un solo candidato NLI alternativo**, come termine di confronto
diretto con Horizon. Valutare il modello specializzato se il limite risulta
essere la scelta tra significati CAA, anziché il recupero dei candidati.
I candidati sono ipotesi: prima di adottarne uno, verificare licenza di
redistribuzione, revisione, esportazione ONNX quantizzata e compatibilità CPU
sulle piattaforme supportate. Un punteggio pubblico su XNLI non vale come
risultato sull'italiano CAA.

**Decisione di sostituzione:** contare separatamente gli errori lessicali
corretti e le scelte corrette peggiorate. Valutare la precisione delle
sostituzioni a copertura comparabile, tenendo separate astensioni e casi
senza il candidato giusto. Adottare un successore solo se migliora il
bilancio rispetto a Horizon sui casi CAA e rispetta i limiti concordati
per download obbligatorio, RAM e latenza a freddo e a caldo. Verificare anche
le regressioni nei task consultivi effettivamente mantenuti. Se nessun
candidato supera questa verifica, resta Horizon.

## 3. Efficienza a parità di qualità

- Eliminare la pianificazione duplicata prima di intervenire sul runtime. Il
  comando Tauri attende una risposta bloccante dal worker: spostare l'attesa
  fuori dal runtime asincrono, preservando priorità, timeout e cancellazione.
- Provare il batch solo dopo aver verificato gli assi dell'export. Confrontare
  risultati, latenza e picco di memoria: il padding può erodere il vantaggio.
  Sperimentare una cache per coppia solo se il riuso residuo giustifica il costo
  oltre la cache di decisione.
- Valutare thread, impostazioni ONNX e rilascio dopo inattività separatamente.
  Misurare se la memoria viene effettivamente restituita al sistema e quanto
  peggiora la successiva richiesta esplicita, anche su macchine da 4 GB.
- Provare un contesto più corto o una preselezione solo controllando che
  l'indizio decisivo e il concetto corretto restino disponibili. Dove il
  lessico dà già una scelta sicura o i candidati sono solo varianti grafiche
  dello stesso concetto, evitare il lavoro neurale automatico.
- Se emerge un successore, verificare primo avvio e aggiornamento dal
  pacchetto Horizon: download verificato, attivazione dopo controllo di
  integrità, nessuna perdita del modello funzionante in caso di errore e
  nessuna doppia installazione a regime.

**Ordine di lavoro:** correttezza e diagnostica → confronto con il lessico e
con un candidato alternativo → ottimizzazioni che preservano la qualità →
decisione sul modello da distribuire. Questa revisione del piano riusa le
misure esistenti; non introduce nuovi risultati sperimentali.
