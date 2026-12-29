# Server MCP di CAA Writer

## Stato reale

CAA Writer include un **server MCP locale** (`caa-mcp`) con trasporto **stdio**.
Non è un servizio remoto e non richiede account. È stato implementato e
verificato in questa sessione: `initialize`, `tools/list`, `tools/call`,
`resources/list`, `resources/read`, `prompts/list`, `prompts/get` e `ping`
funzionano con messaggi JSON-RPC reali su stdin/stdout.

Il server **non** è un client MCP e **non** collega servizi esterni. I servizi
SVGMaker, CleanVector, SVG.new e Svg/icons citati in passato non sono
configurati né usati.

## Perché esiste

Espone la stessa API applicativa della CLI, senza duplicare la logica:

```text
caa-cli / caa-mcp / GUI
          │
          ▼
  automation::dispatch
          │
          ├── policy (read/write/admin, confirm, dry-run)
          ├── registry (metodi, schemi, tool, catalogo)
          └── engine.rs, database, universal, export...
```

Ogni tool MCP corrisponde a un metodo del registro con campo `tool`. Gli alias
solo CLI (`methods`, `speak`) non sono esposti come tool.

## Avvio

```bash
cd src-tauri
cargo build --bin caa-mcp

./target/debug/caa-mcp \
  --data-dir "/percorso/dati" \
  --resources "../resources" \
  --access write
```

| Flag | Valori | Default |
|---|---|---|
| `--data-dir` | percorso | cartella dati dell'app o `CAA_WRITER_DATA_DIR` |
| `--resources` | percorso con `dictionaries/it-core.json` | `resources/` trovata automaticamente |
| `--access` | `read`, `write`, `admin` | `write` |
| `--transport` | `stdio` o `http` | `stdio` |

Per un agente in sola lettura usa `--access read`. Le operazioni distruttive
richiedono `admin` **e** `confirm: true` negli argomenti.

## Trasporto

- **stdio**: messaggi JSON-RPC 2.0 delimitati da riga (standard MCP). In
  ingresso è accettato anche il framing `Content-Length`.
- **HTTP**: `caa-mcp --transport http --bind 127.0.0.1:8765` espone
  `POST /mcp` (JSON-RPC, risposta JSON) e `GET /health`. Il protocollo è
  Streamable HTTP minimale: una richiesta per connessione, sessione riportata
  nell'header `Mcp-Session-Id`. Su indirizzi non loopback serve `--token`.
- I log vanno su **stderr**; **stdout** (stdio) contiene solo protocollo.
- Il server non esegue shell e non espone percorsi arbitrari.

## Handshake di esempio

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Risposta di `initialize` (campi principali):

```json
{
  "protocolVersion": "2024-11-05",
  "capabilities": {
    "tools": {"listChanged": false},
    "resources": {"subscribe": false, "listChanged": false},
    "prompts": {"listChanged": false}
  },
  "serverInfo": {"name": "caa-writer", "title": "CAA Writer", "version": "0.15.20"}
}
```

Il server negozia la versione `2024-11-05`. Il client può proporre una versione
diversa; il server risponde con la propria.

## Tool

`tools/list` restituisce 92 tool generati dal registro. Ogni tool ha:

- `name` con underscore (`project_create`);
- `description` con metodo CLI e livello di rischio;
- `inputSchema` JSON Schema;
- `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`,
  `openWorldHint`);
- `x-caa-method` e, quando presente, `x-caa-example`.

`tools/call`:

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call",
 "params":{"name":"project_list","arguments":{}}}
```

Risposta:

```json
{
  "content": [{"type":"text","text":"{...}"}],
  "structuredContent": {"root":"...","items":[],"count":0},
  "isError": false
}
```

Un errore applicativo reale restituisce `isError: true` e il messaggio nel
testo; non viene trasformato in un finto successo.

### Dry-run da MCP

Aggiungi `dry_run: true` agli argomenti del tool:

```json
{"name":"project_create","arguments":{"path":"x.caadoc","title":"X","dry_run":true}}
```

Il campo viene rimosso prima del dispatch e la risposta contiene
`dry_run: true` senza creare file.

## Risorse

| URI | Contenuto |
|---|---|
| `caa://capabilities` | catalogo JSON generato dal registro |
| `caa://status` | stato applicativo reale |
| `caa://instructions` | istruzioni operative e limiti |

Le risorse sono lette con `resources/read`. Non richiedono rete.

## Prompt

| Nome | Argomenti | Uso |
|---|---|---|
| `create_material` | `request`, `template_id?` | pianifica un materiale CAA |
| `edit_document` | `path`, `request` | modifica un progetto |
| `find_symbol` | `word` | cerca simboli senza inventarli |
| `analyze_text` | `text` | simbolizza e segnala i buchi |

I prompt sono testo di orientamento: non eseguono operazioni da soli. L'agente
deve chiamare i tool e riportare i risultati reali.

## Configurazione in un client MCP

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

La stessa configurazione vale per OpenCode, Codex e Claude Code, purché il
client supporti i server MCP stdio. La Agent Skill è in `agent-skill/`.

## Verifica eseguita

```bash
printf '%s\n%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"app_get_capabilities","arguments":{}}}' \
  | ./target/debug/caa-mcp --data-dir "$TMP/data" --resources ../resources --access read
```

Esito reale in questa sessione: `initialize` ok, 92 tool, chiamata ok con 94
operazioni nel catalogo. I test di framing sono in `caa-mcp.rs` e si eseguono
con `cargo test --bin caa-mcp`.

## Limiti dichiarati

- Il bridge locale è facoltativo. Controllare app.status e riaprire i file
  modificati, senza presumere la sincronizzazione del buffer ProseMirror.
- I job vivono in memoria nel processo MCP e usano una propria istanza del
  motore; l'annullamento è cooperativo.
- Le operazioni di rete dipendono dalla rete e dalle configurazioni locali;
  offline falliscono con un errore esplicito.
- Windows e Linux non sono stati eseguiti in questa sessione.

## Perché i pittogrammi del repository sono originali

Il pacchetto `core` contiene SVG disegnati in casa, con licenza CC BY-NC-SA 4.0
e senza dipendenze da servizi esterni. ARASAAC non è nel repository: le copie
si scaricano online nella cartella dati dell'utente, con licenza CC BY-NC-SA
4.0 e attribuzione a Sergio Palao. Questo mantiene il repository distribuibile
e l'app utilizzabile offline dopo il primo download esplicito.
## Aggiornamenti della libreria per pacchetto (0.16.0)

Cinque tool lavorano sulla libreria intesa come insieme di pacchetti con
versione propria. Chiamano lo stesso dispatch della CLI, quindi errori e regole
di accesso coincidono.

| Tool | Metodo | Effetto |
|---|---|---|
| `library_packages_status` | `library.packages.status` | versioni installata/inclusa/repository per pacchetto, stato e azione |
| `library_update_package` | `library.update_package` | aggiorna un solo pacchetto nella cartella dati |
| `library_packages_update_all` | `library.packages.update_all` | aggiorna i pacchetti indietro |
| `library_packages_rollback` | `library.packages.rollback` | admin, annulla l’ultima installazione con `revision` da `rollback.revision` dello stato e `confirm:true`. Rileggere lo stato dopo ogni operazione |
| `library_package_outline` | `library.package.outline` | obiettivi, pubblico, sottocategorie, documenti |

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"library_packages_status","arguments":{"check_remote":false}}}
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"library_update_package","arguments":{"id":"schede","source":"inclusa","confirm":true}}}
```

Note:

- `check_remote: true` richiede rete; se manca, la risposta resta valida e
  `warnings` lo dichiara. Nessun tool simula un aggiornamento.
- Con `--access read` le due operazioni di scrittura sono rifiutate dal dispatch.
- `confirm: true` serve solo quando il pacchetto è già installato in una
  versione diversa.
- I tool di aggiornamento scrivono in `<data-dir>/library`; non modificano i file
  dell'app né gli altri pacchetti.

## Stili dei materiali nell'Editor universale

CLI e MCP accettano `--dev-library` in debug con motore locale.
`dev.library.design_preview` (`dev_library_design_preview`) esegue i comandi
`set_style` in memoria. Con API 1.1 restituisce `before_svg`, `svg`,
`commands`, `changes` e `revision`. Lo schema descrive i singoli campi dello
stile e richiede da 1 a 500 ID distinti. I blocchi invalidano il lotto.
`dev.library.design_apply` (`dev_library_design_apply`) verifica la stessa
proposta e richiede admin e conferma. Per i parametri, i limiti e il collaudo
vedi [workflow 11](../agent-skill/references/workflows.md#11-editor-universale-e-libreria).
Il piano di riprogettazione si prepara con [questo prompt](PROMPT_PIANO_LIBRERIA_EDITOR.md).

## Controllo degli originali

Con il metodo `library.validate` (tool `library_validate`) usa
`{"bundled":true,"max_issues":0}` per ottenere i conteggi della libreria inclusa
senza le copie del profilo. Ometti max_issues per i dettagli completi tramite
dispatch. Per ID, modalità di confronto e differenza tra piloti e casi del piano
vedi la [procedura di verifica](../agent-skill/references/workflows.md#12-verifica-degli-originali).

## Proposte editoriali in debug

La CLI espone `dev.library.propose`, `dev.library.commit` e `dev.library.retired`.
I tool MCP corrispondenti sono `dev_library_propose`, `dev_library_commit` e
`dev_library_retired`. Sostituiscono le scritture dirette save, add, replace
e delete. Per cambiare un documento usa una sequenza edit di comandi
dell’Editor universale. Per ritirarlo usa retire, reversibile con restore.
La conferma richiede accesso admin, la stessa proposta e la revisione restituita.
Vedi [operazioni, parametri ed esempio](../agent-skill/references/workflows.md#13-revisione-dei-materiali).

## Cronologia editoriale

`dev.library.history` e `dev_library_history` elencano la catena attiva.
`dev.library.rollback` e `dev_library_rollback` richiedono admin, confirm,
revision della cronologia e target da annullare insieme alle voci più recenti.
La proposta batch raccoglie fino a 50 edit distinti in un’unica revisione.
Vedi [esempi e recupero](../agent-skill/references/workflows.md#14-lotti-e-cronologia-della-libreria).

## Bozze dei pacchetti in API 1.2

In debug, Libreria DEV e le coppie `dev.library.propose` / `dev.library.commit`
e `dev_library_propose` / `dev_library_commit` condividono la stessa revisione.
Usa `change.op=package` e un ID ricavato da `dev.library.packages`.
[Comandi ed esempi](../agent-skill/references/workflows.md#15-pacchetto-in-bozza-v3).
La proiezione v3 è privata. Le installazioni ordinarie continuano a usare v2.

## Ricerca per attività in API 1.3

`library.search` e `library_search` accettano query testuale, family_id,
support e printable. Per gli esempi e la distinzione tra famiglie e
correlati vedi il [flusso di confronto](../agent-skill/references/workflows.md#16-ricerca-e-confronto-per-attività).

### Editor universale L07

I binari di sviluppo espongono i comandi `insert_component`, `apply_component`, `update_grid_cell`,
`set_reading_order`, `set_guide_step` e `set_cut_zone` in document.update
per le copie personali e in dev.library.propose per la libreria.
In MCP usa document_update o dev_library_propose. Verifica la revisione
prima di dev_library_commit. [Esempi e limiti](../agent-skill/references/workflows.md#17-aspetto-e-guida).

### Diritti degli allegati L08

Nel flusso pacchetti dell’Editor universale, `dev.library.propose` in CLI
e `dev_library_propose` in MCP accettano `audit_rights` e `review_asset`.
Il primo comando è di sola lettura. Il secondo prepara una decisione sulla
singola occorrenza. Il salvataggio in bozza richiede conferma e revisione.
[Parametri, filtri ed esportazione locale](../agent-skill/references/workflows.md#18-diritti-degli-allegati).

### Edizione completa in sviluppo

Con `dev_library_propose` e `dev_library_commit`, `change.op=edition`
richiede `version` numerica puntata crescente e un edit per ogni documento
attivo. La risposta di anteprima restituisce revision e items senza SVG.
Esaminare prima le pagine tramite batch. Vedi la procedura nella
[guida della skill](../agent-skill/references/workflows.md#22-edizione-completa-della-libreria).
