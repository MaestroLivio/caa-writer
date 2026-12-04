# Motore decisionale semantico — Horizon multilingual-zeroshot-large

Documento tecnico della milestone di integrazione. Descrive ciò che è stato
realmente implementato e verificato, e ciò che resta da fare. Non sostituisce
`Contesto.md`.

## 1. Audit del repository

Mappa reale dei punti di integrazione (nomi verificati nel codice):

| Funzione | File |
|---|---|
| Simbolizzazione per paragrafo | `src-tauri/src/engine.rs` (`symbolize`, `symbolize_internal`) |
| Classificazione dei concetti candidati | `src-tauri/src/symbol_search/mod.rs` (`rank_concepts`, `score_concept`) |
| Alternative del pittogramma | `src-tauri/src/engine.rs` (`build_alternatives`, `library_alternatives`) |
| Lessico, cue di contesto, morfologia | `src-tauri/src/linguistics/` |
| Preferenze e scelte manuali | database SQLite + `src/lib/user-symbols.ts` |
| Documento universale `.caadoc` | `src-tauri/src/universal.rs`, `universal_build.rs` |
| Dispatch condiviso CLI/MCP/GUI | `src-tauri/src/automation/mod.rs` |
| Registro operazioni e schemi | `src-tauri/src/automation/registry.rs` |
| Politica accesso/dry-run/conferme | `src-tauri/src/automation/policy.rs` |
| CLI | `src-tauri/src/bin/caa-cli.rs` |
| Server MCP | `src-tauri/src/bin/caa-mcp.rs` |
| Comandi Tauri | `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs` |
| Impostazioni | `src/lib/components/SettingsDialog.svelte` |

Il motore CAA esistente non è stato riscritto: il DecisionEngine è un servizio
separato che riceve candidati già trovati dal motore di ricerca.

## 2. Artefatto verificato

| Campo | Valore verificato |
|---|---|
| Identificativo | `Horizon-Labs/multilingual-zeroshot-large` |
| Revisione | `5ffbaf9e52d2006798df0a9f58f221273868f8cb` |
| Licenza | Apache-2.0 |
| Parametri | 568.000.000 |
| Architettura | XLM-RoBERTa-large (encoder bge-m3), 24 layer, hidden 1024, vocabolario 250.002, contesto 8.194 |
| Runtime | ONNX Runtime 1.20 (`ort` 2.0.0-rc.9) |
| Tokenizer | `tokenizers` 0.21, `tokenizer.json` ufficiale (17.098.184 byte) |
| Pesi usati | `onnx/model_quantized.onnx`, 1.478.507.418 byte |
| Input ONNX | `input_ids`, `attention_mask` (int64, batch e sequenza dinamici) |
| Output ONNX | `logits` `[batch, 2]`: 0 = not_entailment, 1 = entailment |
| Totale installazione | 1.495.621.601 byte |

Hash ufficiali verificati con `SHA256SUMS` del repository:
`5be69cf31b8eaf05a7d444fc748c860e82936ebac433ccef0a4c65a6d18ee6dc`
(pesi quantizzati), più tokenizer, configurazione, licenza e notice.
Manifest versionato: `resources/decision/horizon-multilingual-zeroshot-large.manifest.json`.

Horizon Large sostituisce Horizon Small (141M parametri, 268.409.234 byte di
pesi): l'installazione rimuove la cartella del modello precedente, quindi non
restano due pesi sul disco. Il download obbligatorio al primo avvio passa da
circa 302 MB a circa 1,5 GB.

La model card dichiara che storicamente etichette e template erano in inglese;
la versione v1.3 aggiunge etichette native. Il progetto usa ipotesi italiane e
lo dichiara nei metadati (`hypothesis_version = it-1`).

## 3. Architettura implementata

```
automation::dispatch / comandi Tauri / CLI / MCP
                    │
                    ▼
        decision::engine::DecisionEngine
                    │
     ┌──────────────┼───────────────────┐
     ▼              ▼                   ▼
 DecisionCache   Scheduler          DecisionAudit
     │              │                   │
     └──────────────┼───────────────────┘
                    ▼
              Core::evaluate
     ┌──────────────┼───────────────────┐
     ▼              ▼                   ▼
 RuleEngine     HypothesisBuilder   ConfidencePolicy
 (omonimi)      (template it-1)     (soglie prudenti)
     │              │                   │
     └──────────────┼───────────────────┘
                    ▼
              HorizonScorer
        ┌───────────┴────────────┐
        ▼                        ▼
 OnnxHorizon (feature onnx)   RuleScorer
```

File:

| File | Responsabilità |
|---|---|
| `decision/types.rs` | Contratti, 15 task, stati, azioni, priorità, validazione |
| `decision/registry.rs` | Task registry e tassonomie predefinite italiane |
| `decision/hypothesis.rs` | Template italiani versionati (`it-1`) |
| `decision/rules.rs` | Vincoli deterministici per omonimi italiani |
| `decision/scores.rs` | Softmax stabile, ranking, margine |
| `decision/policy.rs` | Soglie, astensione, task consultivi |
| `decision/cache.rs` | Cache LRU in memoria con chiavi versionate |
| `decision/audit.rs` | Diagnostica senza testo utente |
| `decision/engine.rs` | Orchestrazione, scheduler a priorità, annullamento, facade |
| `decision/model.rs` | Manifest, verifica SHA-256, installazione atomica, rimozione |
| `decision/onnx.rs` | Sessione ONNX e tokenizer (solo feature `onnx`) |

## 4. Contratto API

Richiesta (`decision.classify` / `decision_classify`):

```json
{
  "task": "pictogram_disambiguation",
  "language": "it",
  "input": {
    "text": "Ho mangiato una pesca.",
    "target": { "text": "pesca", "start": 16, "end": 21 }
  },
  "candidates": [
    { "id": "frutto", "label": "frutto (alimento)" },
    { "id": "attivita", "label": "attività di pesca (catturare pesci)" }
  ],
  "options": { "mode": "suggest", "multi_label": false }
}
```

Gli offset di `target` sono indici di **caratteri Unicode**, non byte.

Risposta: `status`, `selected_candidate_id`, `ranked_candidates` con punteggio e
`score_kind` (`entailment`, `hybrid`, `rule`, `locked`), `decision.action`
(`apply` / `suggest` / `abstain`) e metadati (`method`, `model_revision`,
`cached`, `latency_ms`, `hypothesis_version`, `taxonomy_version`).

Stati: `queued`, `running`, `completed`, `cancelled`, `timed_out`, `invalid`,
`unavailable`, `failed`.

Task: `pictogram_disambiguation`, `communication_intent`, `semantic_category`,
`board_category`, `semantic_search_ranking`, `didactic_template_selection`,
`learning_objective`, `exercise_type`, `social_story_topic`,
`expressed_emotion`, `interactive_action`, `layout_template`,
`caa_semantic_coherence`, `content_cataloguing`, `command_routing`.

## 5. Regole e confidenza

- Una scelta manuale (`locked`) prevale sempre e non viene sovrascritta.
- I candidati `blocked` sono esclusi prima dell'inferenza.
- Per gli omonimi noti (`pesca`, `amo`, `riso`, `porta`, `piano`, `penna`) le
  regole deterministiche entrano nel punteggio con peso 0,7; Horizon fornisce
  il restante 0,3. Senza indizi la regola non scatta e decide il modello.
- I task didattici, emotivi, di catalogazione, coerenza e instradamento comandi
  restano sempre `suggest`: nessuna decisione pedagogica vincolante.
- Le soglie sono state **ricalibrate su Horizon Large** con lo split di
  calibrazione (451 campioni): pavimento assoluto `suggest 0,05`, `apply 0,15`;
  margine globale `0,12` per suggerire e `0,44` per applicare, più margini per
  task. La calibrazione mira a precisione >= 80% per i suggerimenti e >= 95%
  per l'applicazione. `pictogram_disambiguation` mantiene un margine di
  applicazione di 0,20 (sopra lo 0,01 misurato) perché è l'unico flusso che
  modifica da solo il documento e le alternative reali sono più di due.

## 6. Comandi

CLI (con feature ONNX):

```bash
cd src-tauri
cargo build --features onnx --bin caa-cli

caa-cli call decision.status '{}'
caa-cli call decision.model.status '{}'
caa-cli call decision.model.install '{}'
caa-cli call decision.model.verify '{}'
caa-cli call decision.model.remove '{"confirm":true}'
caa-cli call decision.classify '{"task":"communication_intent","text":"Vorrei bere dell'\''acqua."}'
caa-cli call decision.validate - < parametri-casi.json
```

`decision.validate` accetta `{"cases":[...]}` e restituisce `accuracy`,
`abstained`, `mean_latency_ms` ed `errors`. Il corpus curato è
`tests/decision_corpus.json` (23 casi): prodotto da
`python3 scripts/build_decision_corpus.py`.
Il corpus principale è `tests/decision_corpus_500.json`: **649 casi** generati
da `python3 scripts/build_decision_corpus_500.py`, con split deterministico
453 calibrazione / 196 validazione. Il report delle soglie è
`resources/decision/calibration.json`; `decision.calibrate` calcola anche i
margini per singolo task.

MCP: gli stessi metodi sono esposti come `decision_status`,
`decision_classify`, `decision_audit`, `decision_model_status`,
`decision_model_verify`, `decision_model_install`, `decision_model_remove`.
Il server MCP usa lo stesso `dispatch`, quindi la logica non è duplicata.

Tauri: `decision_status`, `decision_classify`, `decision_warmup`,
`decision_model_install`, `decision_model_remove`, `decision_model_verify`.
`decision_classify` attende su `spawn_blocking`, fuori dal runtime asincrono;
`decision_warmup` carica i pesi una volta quando l'editor è pronto, senza
classificare testo dell'utente.

## 7. Verifiche reali eseguite

Ambiente: macOS arm64, build release con feature `onnx`, CPU; modello
installato dalla revisione bloccata e verificato con SHA-256.

| Verifica | Esito |
|---|---|
| Verifica SHA-256 dei file installati | `ok = true` su tutti i file |
| Pesi quantizzati | 1.478.507.418 byte (SHA-256 `5be69…6dc`) |
| Caricamento sessione ONNX | da ~2,6 s (file di 1,5 GB nella cache del sistema) a ~11,9 s a freddo dopo il download |
| Prima classificazione in un processo nuovo | 2,6–11,9 s, `method = neural+rules`, `status = completed` |
| Richieste successive (2 / 5 / 8 / 12 candidati) | circa 0,5 / 0,5–0,6 / 0,7–1,2 / 1,2 s, misurate con `caa-cli rpc` |
| Corpus completo (649 casi), soglie ricalibrate | 308 corretti, 52 errati, 289 astensioni; accuratezza 47,46%, copertura 55,47% |
| Latenza media sul corpus | 658,67 ms per caso (Horizon Small: 109,6 ms) |
| Holdout (196 casi), soglie ricalibrate | 89 corretti, 12 errati, 95 astensioni; copertura 51,53%, precisione 88,12%, accuratezza 45,41% |
| Calibrazione in-sample (453 casi) | 218 corretti, 40 errati, 195 astensioni; copertura 56,95%, precisione 84,50% |
| Disambiguazione dei pittogrammi | 35/35 sia con Large sia con Small |
| Memoria (RSS, release macOS arm64) | 1,71–2,00 GB con sessione ONNX attiva (Small: ~779 MB) |
| `decision.validate` sul corpus curato da 23 casi | 23/23, latenza media 27 ms (misura su Small) |

I punteggi zero-shot non sono probabilità calibrate. Sul caso «pesca/frutto»
il punteggio ibrido con Horizon Large è 0,7895 per «frutto» contro 0,1856 per
«attività di pesca» (margine 0,60), misurato con la build release attuale; il
valore assoluto non va presentato come percentuale di accuratezza.
**Confronto onesto:** con le soglie ricalibrate Large ottiene 308 risposte
corrette su 649 contro le 147 di Small (47,46% contro 22,65%); il task usato in
automatico resta 35/35 per entrambi. Il prezzo è circa cinque volte lo spazio,
sei volte la latenza e più del doppio della RAM. Le soglie di Small, applicate
a Large, davano solo 23,88%: senza ricalibrazione il modello grande sembrava
quasi inutile. La scelta di distribuire Large resta una decisione di prodotto;
il criterio è in `docs/PLAN_HORIZON.md`.

## 8. Integrazione negli editor

Il DecisionEngine è collegato in modo asincrono, con debounce, `cancel_key` e
scarto delle risposte obsolete:

| Editor | File | Task | Comportamento |
|---|---|---|---|
| Digitazione | `src/lib/editor/CaaEditor.svelte` | `pictogram_disambiguation` | dopo la pausa, fino a 6 unità per passata; il candidato selezionato dal modello in modalità `suggest` diventa il simbolo di default delle unità automatiche. Risposte obsolete e scelte manuali escluse. |
| Completamento della parola | `src/lib/editor/CaaEditor.svelte` | `semantic_search_ranking` | riordina candidati locali compatibili con il prefisso. Il testo cambia solo dopo la conferma della proposta. |
| Composizione frase | `UniversalEditor.svelte` | `pictogram_disambiguation` | stesse regole, al massimo 6 unità per frase composta; pesi caricati all'apertura |
| Revisione su richiesta | `App.svelte` (Ribbon «Verifica simboli») | `pictogram_disambiguation` | esamina fino a 12 unità del documento, elenca i suggerimenti con il margine e **non modifica nulla** |
| Alternative del pittogramma | `SidePanel.svelte` | assegnazione dell'editor | mostra in testa il simbolo effettivamente assegnato. |
| Ricerca nel pannello | `SidePanel.svelte` | `semantic_search_ranking` | riordina i risultati già recuperati |
| Categoria semantica | `SidePanel.svelte` | `semantic_category` | mostra la categoria suggerita della parola |
| Coerenza CAA | `SidePanel.svelte` | `caa_semantic_coherence` | verifica dedicata su richiesta, con esito o astensione |
| Comunicatore | `Communicator.svelte` | `communication_intent`, `board_category`, `expressed_emotion` | suggerisce intenzione, tabella ed emozione |
| Story Studio | `StoryStudio.svelte` | `social_story_topic`, `layout_template` | suggerisce tema e tipo di storia |
| Resource Studio | `SidePanel.svelte` | `didactic_template_selection` | suggerisce un modello didattico reale |
| Ispettore elemento | `SidePanel.svelte` | `interactive_action` | propone un tipo di azione del player |
| Browser libreria | `LibraryBrowser.svelte` | `content_cataloguing`, `learning_objective`, `exercise_type` | propone categoria, obiettivo ed esercizio |
| Console CLI | `CliConsole.svelte` | `command_routing` | propone un metodo, senza eseguirlo |

Con le soglie per task molte aree si astengono: è voluto. La UI mostra un
suggerimento solo quando il margine supera la soglia del task e non visualizza
percentuali non calibrate. Per esempio `board_category` richiede margine 0,12,
`semantic_category` 0,42 e `learning_objective` 0,41: sotto quelle soglie la UI
non propone nulla e lascia la scelta manuale.

Le funzioni pure di riordino sono in `src/lib/decision/ranking.ts` e hanno test
Node (`tests/frontend/decision-ranking.test.mjs`). Il client asincrono è in
`src/lib/decision/client.ts`. Le impostazioni invalidano lo stato del motore
dopo installazione/rimozione tramite l'evento `caa-decision-changed`.

## 9. Limiti dichiarati

1. **Copertura e precisione.** Sul corpus il sistema suggerisce il 51,5% dei
   casi holdout, con precisione 88,1%. Le aree deboli (board category, parte
   degli obiettivi) restano quasi sempre in astensione.
2. **Corpus sintetico.** I 649 casi sono scritti a mano ma non annotati da
   clinici o docenti; non sostituiscono un benchmark validato.
3. **Task collegati ma non tutti applicativi.** Tutti i 15 task hanno un hook
   UI; solo alcuni applicano automaticamente (disambiguazione, azione,
   layout). Gli altri restano suggerimenti con conferma manuale.
5. **Memoria su 4 GB.** La RSS misurata con Horizon Large è 1,7–2,0 GB su build
   release macOS arm64. Su una macchina da 4 GB il margine è ridotto; la
   misura su 4 GB reali non è stata eseguita.
6. **Windows e Linux.** Build e runtime non verificati su hardware reale.
7. **Runtime ONNX incluso, pesi separati.** La build di release abilita la
   feature `onnx` e collega staticamente ONNX Runtime: non serve una libreria
   esterna. I pesi del modello (1,5 GB) non sono nel bundle e si installano
   dal Gestore pacchetti. Windows e Linux sono compilati dal workflow ma non
   eseguiti su hardware reale.
8. **Soglie calibrate su corpus sintetico.** I margini vengono dal corpus
   italiano curato, non da annotazioni cliniche; vanno riverificati su dati
   reali prima di alzare la copertura. L'applicazione automatica resta
   limitata alla disambiguazione dei pittogrammi.

## 10. Prossimi passi

1. Usare le regole del lessico esistente (`rank_concepts`) come prior invece
   della tabella locale degli omonimi.
2. Far annotare il corpus da docenti/logopedisti e ricalibrare le soglie.
3. Verificare su hardware reale Windows e Linux il runtime ONNX statico
   (macOS arm64 verificato; Windows/Linux solo compilati in CI).
4. Misurare la RAM su 4 GB e in build release.
5. Valutare un secondo passaggio di reranking sui paragrafi lunghi, sempre
   asincrono e con limite di token.
