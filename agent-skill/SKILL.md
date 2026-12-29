---
name: caa-writer
description: Pilotare CAA Writer (videoscrittore CAA italiano offline) tramite la CLI headless caa-cli o il server MCP caa-mcp. Usa questa skill per creare, analizzare, modificare ed esportare documenti .caadoc, simbolizzare testo italiano, cercare pittogrammi, riprogettare materiali e pacchetti tramite Editor universale e gestire job lunghi, senza inventare risultati.
---

# CAA Writer per agenti

CAA Writer è un'app desktop italiana per la Comunicazione Aumentativa e
Alternativa. Questa skill insegna a pilotarla con la **stessa API applicativa**
esposta in due modi:

- **CLI** `caa-cli`: headless, JSON, adatta a script, CI e debug;
- **MCP** `caa-mcp`: server stdio con tool, risorse e prompt, adatto a client
  agentici che supportano il Model Context Protocol.

Le due interfacce chiamano lo stesso dispatch: stessi metodi, stessi errori,
stesse regole di accesso. Non esistono due implementazioni da tenere allineate.

## Caricamento progressivo

1. Leggi solo questa pagina per orientarti.
2. Apri `references/capabilities.md` (generato dal registro reale) per schemi,
   categorie e nomi dei tool. Non fidarti di elenchi copiati a mano.
3. Apri `references/workflows.md` per i flussi completi.
4. Apri `references/security.md` prima di qualsiasi scrittura o eliminazione.
5. Gli esempi eseguibili sono in `examples/`.

## Installazione nella skill del client

Copia l'intera cartella `agent-skill/` nella directory delle skill del tuo
client, mantenendo `SKILL.md` nella radice della cartella. I percorsi cambiano
tra versioni e client: verifica la documentazione del client.

```bash
# Esempi di destinazione (adatta il percorso alla tua installazione)
cp -R agent-skill ~/.config/opencode/skills/caa-writer
cp -R agent-skill ~/.claude/skills/caa-writer
cp -R agent-skill ~/.codex/skills/caa-writer
```

Per il server MCP aggiungi la configurazione descritta in
`docs/MCP.md`. La skill e il server sono indipendenti: puoi usare la CLI senza
MCP, oppure MCP senza skill.

## Scelta rapida: CLI o MCP

| Situazione | Usa |
|---|---|
| Script, shell, CI, debug di una singola chiamata | CLI |
| Client agentico con supporto MCP | MCP stdio |
| Molte chiamate brevi | `caa-cli rpc` (JSONL, motore avviato una volta) |
| Lavoro lungo (immagini, validazione biblioteca) | `job.start` + polling, solo in `caa-cli rpc` o MCP |
| Serve isolamento totale dei dati | CLI/MCP con `--data-dir` e `--resources` |

In entrambi i casi vale la regola: **leggi prima, scrivi dopo, conferma le
operazioni distruttive**.

## Avvio

```bash
# dalla radice del repository
cd src-tauri
cargo build --bin caa-cli --bin caa-mcp

# CLI
./target/debug/caa-cli --data-dir /tmp/caa-data --resources ../resources info
./target/debug/caa-cli --data-dir /tmp/caa-data --resources ../resources capabilities

# MCP (stdio, una richiesta JSON per riga)
./target/debug/caa-mcp --data-dir /tmp/caa-data --resources ../resources --access write
```

Flag importanti:

| Flag | CLI | MCP | Significato |
|---|---|---|---|
| `--data-dir` | sì | sì | database, asset, progetti |
| `--resources` | sì | sì | lessico, pacchetti, template |
| `--access read\|write\|admin` | sì | sì | limita le operazioni |
| `--dry-run` | sì | no (usa `dry_run: true` negli argomenti del tool) | mostra senza eseguire |
| `--compact` | sì | no | JSON su una riga |

La **radice progetti** è sempre `<data-dir>/projects`. I tool `project_*`
accettano solo percorsi relativi e rifiutano `..`, percorsi assoluti e link
simbolici che escono dalla radice.

## Metodi e tool

- I metodi CLI usano il nome puntato, per esempio `project.create`.
- I tool MCP usano il nome con underscore, per esempio `project_create`.
- La corrispondenza è nel catalogo (`tool` e `x-caa-method`); non indovinarla.
- Due alias sono solo CLI: `methods` e `speak`.

```bash
caa-cli methods
caa-cli call app.capabilities '{}'
caa-cli call project.create '{"path":"demo/cane.caadoc","title":"Il cane"}'
caa-cli call symbolize '{"text":"Il gatto dorme."}'
```

## Flusso minimo sicuro

1. `app.capabilities` → verifica metodi, schemi e modalità.
2. `app.status` → controlla percorsi, database, modello e avvisi.
3. `project.list` → elenca i progetti esistenti.
4. `project.create` oppure `project.open`.
5. `content.validate` / `project.validate` → controlla prima di salvare.
6. `project.export` → PDF, PNG, HTML, SVG, DOCX, PPTX o JSON.
7. Se un pittogramma manca: `search`, `affinities`, poi eventualmente
   `online.search`. **Non inventare simboli** e riporta i warning.

## Progettare i materiali con l'Editor universale

Prima di qualsiasi intervento leggi `references/security.md` e la sezione 11 di
`references/workflows.md`. Distingui aggiornamento utente, progetto personale e
originale della libreria. Lavorare sugli originali richiede una build debug
esplicitamente abilitata e una copia isolata delle risorse.

1. Verifica app.capabilities e prova dev.library.packages in lettura. Se manca
   la modalità sviluppatore, resta in lettura. Verifica la build del repository.
2. Apri il materiale, registra ID, blocchi, azioni, scelte manuali e crediti.
3. Per lo stile usa dev.library.design_preview, esamina SVG e differenze,
   poi solo con approvazione dev.library.design_apply. Il motore esegue
   gli stessi comandi set_style dell'Editor universale. Con API 1.1 verifica
   before_svg, svg, changes e commands. Confronta gli ID richiesti e i campi
   modificati. Se un ID manca, è bloccato o la revisione è scaduta, fermati
   e riapri il documento. Mostra le esclusioni prima di una nuova proposta.
4. Per altre modifiche usa dev.library.propose con edit, add, replace,
   retire o restore. Controlla tutte le pagine e gli avvisi. Solo dopo
   approvazione usa dev.library.commit con la stessa proposta e revisione.
   Consulta dev.library.retired per il ripristino. Vedi references/workflows.md
   §13 per esempi, accessi e controlli. Se mancano i comandi dell’editor,
   descrivi il comando da aggiungere e il test. Non modificare direttamente
   ZIP, manifest o SVG e non usare save/replace per aggirare un limite.
5. Per un lotto usa change.op=batch con edits su materiali distinti.
   Riapri e verifica ogni documento e dev.library.history. Il ripristino
   dev.library.rollback annulla anche le modifiche successive. Mostra prima
   tutti i percorsi coinvolti e ottieni approvazione. Vedi references/workflows.md §14.

6. Per le bozze dei pacchetti (API 1.2) usa dev.library.propose con
   change.op=package, package_id e command.op=inspect o audit. Controlla
   gli ID attivi, le pagine, i collegamenti e la destinazione. Mostra
   le differenze prima della conferma. Usa il §15 di references/workflows.md
   per ordine, percorsi, varianti, copertina, attribuzione e dipendenze.
   La bozza resta esclusa dalla distribuzione.

7. Per cercare o confrontare attività con API 1.3 usa library.search o
   library_search in lettura. Riprendi activity.family_id dal risultato.
   Distingui supporto del materiale, varianti e suggerimenti correlati.
   Vedi references/workflows.md §16. Non scrivere nel catalogo per un confronto.

8. Per L07 usa i binari di sviluppo src-tauri/target/debug/caa-cli e caa-mcp
   del checkout CAAWriter. Verifica lo schema di dev.library.propose. Se il
   server registrato non espone questi strumenti usa la CLI di sviluppo.
   Crea elementi con insert_component su un’area libera. Confronta la resa
   prima di approvare e verifica i ritagli anche nel PDF. Applica colori e
   bordi con apply_component, modifica una cella per ID con
   update_grid_cell. Ordine, guida e ritaglio si provano in Aspetto e guida
   e Prova utilizzatore. Leggi references/workflows.md §17 prima di agire.

9. Per le attribuzioni L08 usa audit_rights in lettura sui pacchetti
   di Redazione. Verifica prima catalog, missing e stale. Non dedurre diritti
   da un nome file o da una corrispondenza binaria. Per review_asset richiedi
   document_id, asset e sha256 della stessa occorrenza. Esamina la decisione
   prima della conferma. Vedi references/workflows.md §18.

10. Per installare o ripristinare pacchetti L09 verifica che il binario esponga
    `library.packages.rollback`. Leggi lo stato nel profilo destinatario.
    Usa `inclusa` offline. Per annullare, mostra ID e versione da rimuovere,
    usa solo la revisione confermata e rileggi lo stato. Se la revisione cambia,
    fermati. Vedi references/workflows.md §19. Per editare materiali e pacchetti
    continua a usare le proposte dell’Editor Universale.

## Libreria: aggiornamenti per pacchetto

La libreria è divisa in pacchetti (categorie) con una versione propria. Prima di
aggiornare qualcosa, leggi lo stato reale: non dedurre che un pacchetto sia
vecchio perché l'app lo dice una volta.

```bash
# stato offline di tutti i pacchetti
caa-cli call library.packages.status '{}'
# stato con confronto sul repository (richiede rete; se manca, arriva un avviso)
caa-cli call library.packages.status '{"check_remote":true}'
# scheda didattica: obiettivi, pubblico, sottocategorie, documenti
caa-cli call library.package.outline '{"id":"teacch"}'
# aggiorna un solo pacchetto dalla copia inclusa
caa-cli call library.update_package '{"id":"schede","source":"inclusa","confirm":true}'
```

Tre versioni per pacchetto: `installed_version` (profilo dell'utente),
`bundled_version` (inclusa nell'app), `remote_version` (repository). `status` è
`aggiornato` o `aggiornabile`; `action` è `inclusa`, `repository` o `nessuna`.

Regole:

- `source`: `inclusa` funziona sempre offline; `repository` scarica dal branch
  `main`; `auto` prova il repository e ripiega sulla copia inclusa.
- L'aggiornamento scrive solo nella cartella dati dell'utente: non tocca i file
  dell'app e non modifica gli altri pacchetti.
- Per sostituire una versione installata serve conferma. Un aggiornamento
  a una versione precedente è rifiutato. Usa il ripristino autorizzato.
- Ogni installazione mantiene la generazione precedente. Non alterare gli
  indici o i file gestiti. Conserva le personalizzazioni come copie autonome.
- Non esiste un aggiornamento della libreria intera come singola operazione:
  `library.packages.update_all` aggiorna solo i pacchetti indietro.

## Regole non negoziabili

- Non dichiarare un test eseguito se non lo hai eseguito.
- Non descrivere come funzionante ciò che il dispatch rifiuta o che richiede
  rete/credenziali non configurate.
- Non sovrascrivere le preferenze manuali dell'utente.
- Non usare `confirm: true` per aggirare una richiesta dell'utente: la conferma
  è una decisione umana, non un default dell'agente.
- Con `--access read` ogni scrittura è rifiutata dal dispatch, non solo dal
  prompt del modello.
- Il testo originale del documento resta la fonte di verità.

## Limiti dichiarati di questa versione

- **Bridge locale facoltativo**. Controlla app.status. Per prove isolate
  usa --no-bridge. La build aggiornata con --dev-library esclude il bridge.
  Non dare per scontato che una scheda aperta abbia acquisito le modifiche.
- **MCP**. Usa stdio per le prove. È disponibile anche un trasporto HTTP
  minimale. Mantieni locale la modalità di sviluppo.
- **Job**: girano in un thread con una propria istanza del motore; lo stato è in
  memoria e si perde alla chiusura del processo. L'annullamento è cooperativo.
- **Rete**: le operazioni online falliscono esplicitamente offline. ARASAAC è
  CC BY-NC-SA 4.0 (Sergio Palao): conserva attribuzione e licenza.
- **Piattaforme**: il codice è multipiattaforma, ma in questa sessione sono
  stati eseguiti test solo su macOS. Windows e Linux non sono stati verificati.
- **Corpus semantico**: `cargo test --test semantic_corpus` richiede il catalogo
  ARASAAC locale. Imposta CAA_REQUIRE_SEMANTIC=1 per impedire un esito
  positivo senza misurazione. Per un pacchetto fuori dal checkout imposta
  CAA_SEMANTIC_RESOURCES al percorso assoluto della cartella contenente
  dictionaries/it-core.json e symbol-packs/arasaac/manifest.json. Usa un
  lessico identico al checkout. Riporta i conteggi di tests/last_report.json.
  Gli SVG identici possono avere più ID. Verifica contesto e crediti prima
  di proporre associazioni nell’Editor universale. Vedi il §9 del piano.

## Riferimenti

- `references/capabilities.md` — catalogo completo generato.
- `references/workflows.md` — ricette CLI e MCP.
- `references/security.md` — accesso, conferme, path safety, licenze.
- `examples/cli.md` — comandi copiabili.
- `examples/mcp.jsonl` — sequenza MCP di esempio.
- `docs/AGENT.md` e `docs/MCP.md` nel repository — documentazione estesa.
