# CAA Writer · Prime cinque attività

[Piano di riferimento](PIANO_MIGLIORAMENTO.md) · 27 dicembre 2026 · Commit `a78b03e95d91330d09145d0626bc2ff95d6054dd`

Le schede descrivono il primo intervento di ciascuna attività. Gli esiti locali sono riepilogati qui; i criteri delle singole schede restano il riferimento per le verifiche di rilascio.

### Stato dopo il primo intervento locale

| Scheda | Realizzato e verificato | Ancora da fare |
|---|---|---|
| R02 | Scrittura esclusiva del temporaneo `.caadoc.tmp`, sincronizzazione prima della sostituzione, errore su voci ZIP e asset senza dati. Prove di interruzione, duplicato ZIP e concorrenza superate. | Prove GUI, disco pieno reale ed export. Dopo un arresto, un temporaneo residuo blocca la stessa destinazione: usare Salva con nome e conservare la copia per il recupero. |
| R01 | Tolta l'apertura automatica; i tre punti dell'interfaccia rimandano alla pagina GitHub. Test del rifiuto prima della pianificazione superato. | Firma, verifica e prove su sistemi reali prima della riattivazione. |
| R03 | [Inventario CSV](INVENTARIO_ATTRIBUZIONI.csv) riproducibile con `python3 scripts/audit_library_credits.py > inventario.csv`. 2.509 occorrenze in 292 documenti su 350; 757 contenuti distinti per impronta dei byte archiviati. | Tutte le righe sono da chiarire. Nessun materiale riscritto. |
| R06 | Test frontend aggiunti a build e Pages. Riepilogo locale verificato con risorse assenti. Con `CAA_REQUIRE_SEMANTIC=1` il test blocca il rilascio se il catalogo manca. | Eseguire i workflow su GitHub e le prove con catalogo, modello e server presenti. |
| R07a–c | [Accesso OAuth desktop e sincronizzazione](GOOGLE_DRIVE.md). Su macOS prove reali del backend: consenso, identità Drive, Portachiavi, rinnovo, scollegamento, caricamento e recupero di dati fittizi, deduplicazione e conservazione della copia locale. | Collaudo GUI su due computer, Windows e prove con quota esaurita. Ricezione delle versioni su scelta dell'utente. |

## 1 · R02 — Conservare l'ultima copia valida se la creazione dello ZIP fallisce

**Responsabile proposto:** sviluppo Rust. **Avvio:** immediato.

In `src-tauri/src/export/caadoc.rs:38–118` il temporaneo ha un nome prevedibile; `write_entry` alle righe 246–260 restituisce successo se la creazione di una voce fallisce. La prima modifica deve rendere osservabile l'errore prima di sostituire il file.

1. Creare in una directory temporanea `prova.caadoc` con testo «La penna è blu», simbolo bloccato, preferenza e attribuzione di prova. Conservare una copia dei byte iniziali.
2. Modificare il testo in «La penna è verde». Simulare nel test un errore di creazione, a turno, per `manifest.json`, `document.json`, `preferences.json`, `licenses.json`, `plain.txt` e l'asset selezionato. Simulare separatamente un errore di chiusura dell'archivio.
3. Per ogni caso verificare: esito di errore, file iniziale identico byte per byte, riapertura con «blu», nessuna indicazione di successo. In interfaccia «verde» resta modificabile e da salvare.
4. Riprovare senza errore: riaprire «verde» con simbolo, preferenza e attribuzione. Provare due scritture concorrenti sulla stessa destinazione: nessun temporaneo condiviso, nessuna sovrascrittura silenziosa.

**Chiusura:** allegare la prova che fallisce prima della correzione e passa dopo, più gli esiti di `src-tauri/tests/universal_documents.rs`. Aprire un'attività distinta per estendere la protezione agli export.

## 2 · R01 — Impedire l'apertura di aggiornamenti non verificati

**Responsabili proposti:** sviluppo desktop e responsabile della distribuzione. **Decisione necessaria:** chi autorizza la firma delle release.

`src-tauri/src/downloads.rs:213–249` passa il download all'apertura. La produzione dei checksum in `.github/workflows/release.yml:257–318` va collegata a una verifica di autenticità prima dell'avvio.

Usare file fittizi e un sostituto dell'operazione di apertura che conti le chiamate, senza avviare programmi.

| Dati del test | Aperture attese | Risultato visibile |
|---|---:|---|
| Download incompleto o contenuto diverso da quello atteso | 0 | Indicare il mancato completamento o la verifica fallita e consentire di riprovare |
| Firma assente, non valida o provenienza non verificabile | 0 | Aggiornamento sospeso; versione installata disponibile |
| Pacchetto valido per altra piattaforma o versione inattesa | 0 | Incompatibilità esplicita |
| Pacchetto completo, autenticato e previsto per il sistema | 1 | Indicare che l'installazione richiede ancora conferma |

**Chiusura:** allegare i quattro esiti e la verifica su macOS e Windows. Finché manca una procedura approvata, lasciare disattivata l'apertura automatica.

## 3 · R03 — Ricostruire la provenienza degli asset incorporati

**Responsabili proposti:** curatela dei materiali e sviluppo dei generatori. **Avvio:** immediato, in sola lettura.

**Inventario misurato il 27 dicembre.** Per ripeterlo, elencare con `unzip -Z1` le voci dei `.caadoc` sotto `resources/library/`, filtrare i percorsi `assets/` e contare sia le occorrenze sia i percorsi interni distinti. I nomi uguali possono corrispondere a contenuti diversi.

| Gruppo | Percorsi distinti | Occorrenze | Verifica richiesta |
|---|---:|---:|---|
| `arasaac.picto.<numero>.svg` | 705 | 1.909 | Confrontare codice, immagine e fonte originale |
| Altri nomi `arasaac.*` | 57 | 599 | Ricostruire l'associazione degli alias dalla fonte del materiale |
| `core.place.school.svg` | 1 | 1 | Accertare autore e condizioni d'uso separatamente |
| **Totale** | **763** | **2.509** | |

**Primo caso verificato:** `resources/library/boards/boards.agenda-tempo.caadoc` contiene sia `arasaac.object.phone.svg` sia `arasaac.picto.11195.svg`; `licenses.json` contiene `[]`. Trattarli come due risorse distinte.

**Consegna richiesta:** una riga per occorrenza con ID materiale, percorso interno, identificatore del contenuto, fonte, autore, URL, licenza, vincoli e stato (`verificata`, `da chiarire`, `esclusa`). Per i pittogrammi ARASAAC confermati riportare Sergio Palao, ARASAAC e CC BY-NC-SA 4.0. Evitare attribuzioni dedotte dal prefisso.

**Chiusura:** riconciliare tutte le righe con l'inventario; nessuna risorsa irrisolta fra quelle proposte per la distribuzione. Verificare su copie la sopravvivenza dei crediti a modifica, riapertura ed esportazione.

## 4 · R06 — Rendere visibili i controlli saltati

**Responsabile proposto:** manutenzione CI. **Avvio:** immediato.

`release.yml:101` esegue già le prove frontend. Estendere il controllo a `.github/workflows/build.yml:45–53` e `pages.yml:35` prima della pubblicazione web. Distinguere la verifica del numero di frasi dall'effettiva misurazione semantica (`src-tauri/tests/semantic_corpus.rs:89–110`) e il controllo dei prerequisiti dalla prova del servizio (`src-tauri/tests/ai_service_live.rs:14–25`).

| Condizione | Esito richiesto |
|---|---|
| Test frontend fallito | Nessuna pubblicazione dipendente da quel controllo |
| Catalogo assente | Segnalare «accuratezza non misurata», senza riutilizzare `last_report.json` di una prova precedente |
| Modello o server assente | Segnalare «servizio IA non provato» e indicare quale risorsa manca |
| Risorse presenti | Allegare esito della prova effettiva associato al commit corrente |

**Chiusura:** allegare due riepiloghi di prova, con e senza risorse. Se una verifica obbligatoria manca, bloccare la pubblicazione interessata. Nessun download implicito del modello per far risultare verde il controllo.

## 5 · R07a — Collegare e recuperare un profilo senza confondere gli omonimi

**Responsabili proposti:** prodotto, interfaccia e servizi locali. **Avvio:** simulazione con dati fittizi. Autorizzazione Google reale esclusa da questa prima prova.

`src-tauri/src/profiles.rs:202–239` aggiorna il profilo per ID. Lo scollegamento deve essere distinto da `delete_profile` alle righe 242–250 e dal comando di rimozione in `src/lib/components/ProfileManager.svelte:362–363`.

**Preparazione:** account di prova A con due profili chiamati «Classe», identificatori remoti P1 e P2. P1 contiene `Agenda.caadoc`, P2 contiene `Merenda.caadoc`. Sul secondo computer esiste già un profilo locale «Classe» con `Lettura.caadoc`. Usare un servizio simulato che registri soltanto quantità e destinazione delle operazioni.

| Azione | Risultato richiesto |
|---|---|
| Aprire «Collega Google Drive» e annullare | Nessun documento trasferito e nessun collegamento salvato |
| Selezionare «Recupera profilo» | Distinguere P1 e P2 con informazioni comprensibili, ad esempio un'etichetta scelta dall'utente e un'anteprima dei materiali |
| Recuperare P1 sul secondo computer | `Agenda.caadoc` compare nel profilo importato; `Lettura.caadoc` rimane nel profilo locale; `Merenda.caadoc` resta escluso |
| Recuperare P1 una seconda volta | Riconoscere il collegamento esistente; nessun duplicato |
| Modificare offline e scollegare con trasferimento in sospeso | Mostrare che le modifiche sono solo locali; sospendere la coda e conservare entrambe le copie |
| Collegare un altro account | Nessuna operazione della coda di A parte verso il nuovo account |

**Testo proposto per la conferma:** «I documenti selezionati e le impostazioni di questo profilo saranno salvati anche su Google Drive. Una copia rimarrà su questo computer. Puoi scollegare il profilo in qualsiasi momento.» Mostrare account e selezione prima di «Conferma e sincronizza».

**Chiusura:** allegare esiti dei sei casi simulati e approvazione dei dati trasferibili. L'attivazione reale richiede anche configurazione Google autorizzata, controlli R08 e prove R07b–c su due computer previste nel piano.
