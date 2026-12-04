<script lang="ts">
  import { onMount } from "svelte";
  import { EditorState, Plugin, PluginKey, TextSelection } from "prosemirror-state";
  import type { Transaction } from "prosemirror-state";
  import { Decoration, DecorationSet, EditorView } from "prosemirror-view";
  import type { Mark, Node as PMNode } from "prosemirror-model";
  import { closeHistory, history, redoDepth, undo, redo, undoDepth } from "prosemirror-history";
  import { keymap } from "prosemirror-keymap";
  import {
    baseKeymap,
    selectAll,
    setBlockType,
    splitBlock,
    toggleMark,
  } from "prosemirror-commands";
  import {
    addColumnAfter,
    addRowAfter,
    deleteColumn,
    deleteRow,
    isInTable,
    mergeCells,
    splitCell,
  } from "prosemirror-tables";
  import {
    liftListItem,
    sinkListItem,
    splitListItem,
    wrapInList,
  } from "prosemirror-schema-list";
  import { schema } from "./schema";
  import { tokenForSelection } from "./selection";
  import { unitsForParagraph, unitTitle } from "./units";
  import type { UnitTokenLike } from "./units";
  import { completedSentenceBefore, lastSentence } from "./sentence";
  import type { FormattingState } from "./formatting";
  import { api, isTauri } from "../api";
  import { webSymbolizeParagraph } from "../web/arasaac";
  import type { SymbolLanguage } from "../web/arasaac";
  import { get } from "svelte/store";
  import { language } from "../i18n";
  import { isExplicitContent } from "../content-filter";
  import type { Alternative, CaaMode, CaaToken, Intensity } from "../types";
  import { classify, decisionUsable, warmupDecisionModel } from "../decision/client";
  import { charLength, isNeuralMethod } from "../decision/ranking";
  import { predictionModifiers, predictionShortcut, predictionWords, wordKey } from "./prediction";
  import type { PredictionModifier } from "./prediction";

  const unitKey = (pid: string, index: number) => `${pid}:${index}`;

  interface Props {
    mode: CaaMode;
    intensity: Intensity;
    documentKey: string;
    commercialOnly: boolean;
    /// Bordo del pittogramma (nessuno, immagine, immagine+testo, separato, divisore).
    borderStyle: string;
    packId: string | null;
    selectedUnit: { pid: string; index: number } | null;
    /// Simbolizzazione automatica: se disattivata i pittogrammi restano memorizzati
    /// ma non vengono ricalcolati né mostrati.
    autoEnabled: boolean;
    /// Reranking contestuale con il modello locale (già verificato come disponibile).
    neural: boolean;
    /// Reranking Horizon con il modello semantico: indipendente dal modello GGUF
    /// facoltativo, resta attivo anche quando quello non è installato.
    horizon?: boolean;
    predictiveSuggestions?: boolean;
    predictionModifier?: PredictionModifier;
    /// Inserisce automaticamente i pittogrammi ARASAAC per le parole fuori
    /// lessico, dopo l'analisi e senza bloccare la digitazione.
    onlineAutoInsert?: boolean;
    globalSymbols?: boolean;
    /// Simbolizzazione delle parole grammaticali, per categoria.
    symbolizeArticles: boolean;
    symbolizePrepositions: boolean;
    symbolizeConjunctions: boolean;
    /// Se falso, i simboli applicati a mano non vengono mostrati (restano
    /// salvati nel documento): utile per la stampa o per ridurre il carico
    /// visivo senza perdere le scelte.
    showExplicitSymbols?: boolean;
    /// Compatibilità con le preferenze salvate: la disposizione è sempre
    /// ancorata alla parola, quindi il valore non determina più il rendering.
    symbolLayout?: "riga" | "parola";
    onSelectToken: (pid: string, token: CaaToken) => void;
    /// Menu contestuale del pittogramma (blocco, visibilità, modificatori).
    onTokenMenu: (pid: string, token: CaaToken, at: { x: number; y: number }) => void;
    onError: (message: string) => void;
    onAnalyzed: (byParagraph: Map<string, CaaToken[]>) => void;
    /// Stato di formattazione della selezione: serve al Ribbon per mostrare
    /// i pulsanti attivi (grassetto, corsivo, allineamento, tabella...).
    onFormattingChange?: (state: FormattingState) => void;
    /// Vero quando il testo del documento cambia (non le sole associazioni).
    onDocChanged?: () => void;
    /// Attesa prima dell'analisi lessicale (profilo prestazionale).
    analysisDebounceMs?: number;
    /// Attesa prima della rifinitura neurale.
    refineDebounceMs?: number;
    /// Profilo attivo: le preferenze di un profilo non si applicano agli altri.
    profileId?: string | null;
    /// Indicatore non invasivo «Analisi in corso».
    onAnalysisState?: (active: boolean) => void;
    /// Misure reali raccolte nel WebView per il pannello Diagnostica.
    onMetrics?: (metrics: {
      input_samples: number;
      input_p95_ms: number;
      input_worst_ms: number;
      update_p95_ms: number;
      analysis_runs: number;
      long_tasks: number;
      longest_task_ms: number;
      last_analysis_ms: number;
    }) => void;
  }

  let {
    mode,
    intensity,
    documentKey,
    commercialOnly,
    borderStyle,
    packId,
    selectedUnit,
    autoEnabled,
    neural,
    horizon = true,
    predictiveSuggestions = true,
    predictionModifier = "ctrl",
    onlineAutoInsert = false,
    globalSymbols = false,
    symbolizeArticles,
    symbolizePrepositions,
    symbolizeConjunctions,
    showExplicitSymbols = true,
    onSelectToken,
    onTokenMenu,
    onError,
    onAnalyzed,
    onFormattingChange,
    onDocChanged,
    analysisDebounceMs = 240,
    refineDebounceMs = 600,
    profileId = null,
    onAnalysisState,
    onMetrics,
  }: Props = $props();

  let host: HTMLDivElement;
  let view: EditorView | null = null;
  let editorFrame: HTMLDivElement;
  let predictionBar: HTMLDivElement | undefined = $state();
  let predictions = $state<{ word: string; symbol?: Alternative }[]>([]);
  let predictionPosition = $state({ x: 0, y: 0 });
  let predictionTimer: ReturnType<typeof setTimeout> | null = null;
  let predictionSeq = 0;
  let predictionInteraction = false;
  let predictionTarget: ReturnType<typeof completionTarget> = null;
  let acceptedPrediction: { doc: PMNode; pid: string; start: number; word: string; symbol: Alternative } | null = null;
  const shortcutLabel = $derived(predictionModifiers.find((value) => value.id === predictionModifier)?.label ?? "Ctrl");
  const predictionKey = `prediction:${Math.random().toString(36).slice(2)}`;

  const tokensByPid = new Map<string, CaaToken[]>();
  const analyzedSignature = new Map<string, string>();

  // Scelte manuali nella PWA. Nel desktop l'override vive nel database; nel
  // browser non esiste un database, quindi si conserva qui e si riapplica a
  // ogni rianalisi: senza questo passaggio la scelta dell'utente sparirebbe
  // al primo tasto premuto, violando la regola «l'IA propone, non decide».
  const WEB_OVERRIDES_KEY = "caa.web.symbol-overrides.v1";
  interface WebOverride {
    surface: string;
    symbol_id: string;
    image: string | null;
    svg: string | null;
    label: string;
  }
  const webOverrides = new Map<string, WebOverride>();
  function loadWebOverrides(): void {
    if (isTauri()) return;
    try {
      const raw = localStorage.getItem(WEB_OVERRIDES_KEY);
      const parsed = raw ? (JSON.parse(raw) as Record<string, WebOverride>) : {};
      for (const [key, value] of Object.entries(parsed)) {
        if (value && typeof value.symbol_id === "string") webOverrides.set(key, value);
      }
    } catch {
      /* preferenze illeggibili: si riparte senza scelte manuali */
    }
  }
  function saveWebOverrides(): void {
    if (isTauri()) return;
    try {
      const out: Record<string, WebOverride> = {};
      for (const [key, value] of webOverrides) out[key] = value;
      localStorage.setItem(WEB_OVERRIDES_KEY, JSON.stringify(out));
    } catch {
      /* quota piena: le scelte restano valide per questa sessione */
    }
  }
  const normalizeSurface = (value: string) =>
    value
      .replace(/[\u2019\u02bc`´]/g, "'")
      .normalize("NFC")
      .trim()
      .toLocaleLowerCase("it-IT");

  /// Stessa formula del motore Rust per la chiave dell'unità: parola
  /// normalizzata e numero di occorrenza precedente nello stesso paragrafo.
  const stableKeyFor = (
    pid: string,
    tokens: CaaToken[],
    index: number,
    surface: string
  ): string => {
    const normalized = normalizeSurface(surface);
    const occurrence = tokens.filter(
      (item) => item.index < index && normalizeSurface(item.surface) === normalized
    ).length;
    return `${pid}:${normalized}:${occurrence}`;
  };

  /// Rimette le scelte manuali sopra il risultato automatico.
  function mergeWebOverrides(pid: string, tokens: CaaToken[]): CaaToken[] {
    if (webOverrides.size === 0) return tokens;
    return tokens.map((token) => {
      // Le preferenze salvate prima delle chiavi stabili usano `pid:indice`:
      // si leggono ancora, purché la parola coincida.
      const override =
        webOverrides.get(token.unit_key ?? `${pid}:${token.index}`) ??
        webOverrides.get(`${pid}:${token.index}`);
      if (!override || normalizeSurface(override.surface) !== normalizeSurface(token.surface)) {
        return token;
      }
      return {
        ...token,
        symbol_id: override.symbol_id,
        pack_id: "arasaac-online",
        image: override.image,
        svg: override.svg,
        symbol_label: override.label,
        concept_label: override.label,
        meaning: override.label,
        strategy: "manual",
        confidence: 1,
        approximate: false,
        locked: true,
      };
    });
  }
  let debounce: ReturnType<typeof setTimeout> | null = null;
  let analyzing = false;
  let queued = false;
  let refineTimer: ReturnType<typeof setTimeout> | null = null;
  let refineSeq = 0;
  let refineRequestId = "";
  const refinedSignature = new Map<string, string>();

  // Horizon reranking state (come in App.svelte)
  let horizonTimer: ReturnType<typeof setTimeout> | null = null;
  let horizonRunning = false;
  /// Ultima firma valutata per unità stabile: `<contesto>\0<candidati>`.
  /// Rivaluta solo quando cambia la frase o l'insieme dei candidati, invece
  /// di ripetere la stessa inferenza a ogni ridisegno.
  const horizonSignatures = new Map<string, string>();

  let analyzeSeq = 0;
  let onlineBusy = false;
  /// Parole già richieste alle API in questa sessione: evita richieste
  /// ripetute e il ciclo analisi → rete → analisi.
  const onlineAttempted = new Set<string>();

  // Misure raccolte nel WebView: sono tempi reali, non stime. Gli array
  // contengono gli ultimi 200 campioni, sufficienti per un p95 significativo
  // senza far crescere la memoria durante una sessione lunga.
  const inputSamples: number[] = [];
  const updateSamples: number[] = [];
  let lastKeyAt = 0;
  let analysisRuns = 0;
  let lastAnalysisMs = 0;
  let longTasks = 0;
  let longestTaskMs = 0;

  function percentile(values: number[], ratio: number): number {
    if (values.length === 0) return 0;
    const sorted = [...values].sort((a, b) => a - b);
    const index = Math.min(sorted.length - 1, Math.floor(sorted.length * ratio));
    return Math.round(sorted[index] * 10) / 10;
  }

  function reportMetrics() {
    onMetrics?.({
      input_samples: inputSamples.length,
      input_p95_ms: percentile(inputSamples, 0.95),
      input_worst_ms: inputSamples.length ? Math.round(Math.max(...inputSamples) * 10) / 10 : 0,
      update_p95_ms: percentile(updateSamples, 0.95),
      analysis_runs: analysisRuns,
      long_tasks: longTasks,
      longest_task_ms: Math.round(longestTaskMs * 10) / 10,
      last_analysis_ms: Math.round(lastAnalysisMs * 10) / 10,
    });
  }

  const newPid = (): string =>
    `p${Date.now().toString(36)}${Math.random().toString(36).slice(2, 7)}`;

  interface ParagraphInfo {
    pid: string;
    text: string;
    style: string;
    merges: { start: number; end: number }[];
    splits: { start: number; end: number }[];
  }

  function signatureFor(paragraph: ParagraphInfo): string {
    return `${paragraph.text}\u0001${mode}\u0001${intensity}\u0001${commercialOnly}\u0001${packId ?? ""}\u0001${documentKey}\u0001${symbolizeArticles}\u0001${symbolizePrepositions}\u0001${symbolizeConjunctions}\u0001${JSON.stringify(paragraph.merges)}\u0001${JSON.stringify(paragraph.splits)}`;
  }

  // --- Unità CAA nel flusso del testo -------------------------------------
  //
  // Il pittogramma non è più un livello separato dalla scrittura: è una
  // decorazione inline sulla parola o sull'espressione. ProseMirror non vede
  // nodi aggiuntivi, quindi la selezione, il cursore e la copia restano quelli
  // del testo; il pittogramma segue la parola anche quando va a capo.
  //
  // Le regole CSS dei simboli sono generate una volta per disegno: due
  // occorrenze della stessa parola condividono la stessa URL, senza duplicare
  // il PNG nel DOM.

  function unitOptions(): {
    mode: string;
    autoEnabled: boolean;
    showExplicitSymbols: boolean;
    explicit: (token: UnitTokenLike) => boolean;
  } {
    return {
      mode,
      autoEnabled,
      showExplicitSymbols,
      explicit: (token) =>
        isExplicitContent(
          token.surface,
          token.symbol_label,
          token.concept_label,
          token.meaning
        ),
    };
  }

  function escapeCssUrl(value: string): string {
    return value.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/[\r\n]+/g, "");
  }

  function escapeXml(value: string): string {
    return value
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function svgDataUrl(svg: string): string {
    const trimmed = svg.trim();
    if (trimmed.startsWith("data:")) return trimmed;
    return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(trimmed)}`;
  }

  function partUrl(part: { image?: string | null; svg?: string | null }): string | null {
    if (part.image) return part.image;
    if (part.svg && part.svg.trim()) return svgDataUrl(part.svg);
    return null;
  }

  /// Composizione (es. «cane» + «grande») in un unico SVG: una sola immagine
  /// per la regola CSS, dimensionata come le altre.
  function compositeUrl(
    parts: { image?: string | null; svg?: string | null }[]
  ): string | null {
    const urls = parts
      .map((part) => partUrl(part))
      .filter((value): value is string => Boolean(value));
    if (urls.length === 0) return null;
    if (urls.length === 1) return urls[0];
    const cell = 100;
    const body = urls
      .map(
        (url, index) =>
          `<image href="${escapeXml(url)}" x="${index * cell}" y="0" width="${cell}" height="${cell}" preserveAspectRatio="xMidYMid meet"/>`
      )
      .join("");
    return svgDataUrl(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${cell * urls.length} 100">${body}</svg>`
    );
  }

  function symbolUrl(token: CaaToken): string | null {
    if (token.image) return token.image;
    if (token.svg && token.svg.trim()) return svgDataUrl(token.svg);
    if (token.composition.length > 0) return compositeUrl(token.composition);
    return null;
  }

  const symbolRules = new Map<string, string>();
  const pendingRules: string[] = [];
  let symbolStyle: HTMLStyleElement | null = null;

  function ensureSymbolStyle(): HTMLStyleElement {
    if (symbolStyle && symbolStyle.isConnected) return symbolStyle;
    symbolStyle = document.createElement("style");
    symbolStyle.id = "caa-symbol-rules";
    symbolStyle.textContent = [...symbolRules.values()].join("\n");
    pendingRules.length = 0;
    document.head.append(symbolStyle);
    return symbolStyle;
  }

  function registerSymbol(key: string, token: CaaToken): void {
    if (symbolRules.has(key)) return;
    const url = symbolUrl(token);
    if (!url) return;
    const width =
      token.composition.length > 1
        ? `;--caa-symbol-width:calc(var(--symbol-size) * ${token.composition.length})`
        : "";
    const rule = `.caa-unit[data-caa-symbol="${key}"]{--caa-symbol-image:url("${escapeCssUrl(url)}")${width}}`;
    symbolRules.set(key, rule);
    pendingRules.push(rule);
  }

  function flushSymbolRules(): void {
    if (pendingRules.length === 0) return;
    const style = ensureSymbolStyle();
    if (pendingRules.length === 0) return;
    style.append(document.createTextNode(`${pendingRules.join("\n")}\n`));
    pendingRules.length = 0;
  }

  const decorationsKey = new PluginKey("caa-units");

  /// Costruisce una decorazione per ogni unità visibile. Il range è relativo
  /// al paragrafo; `pos + 1` porta all'inizio del contenuto inline.
  function buildDecorations(doc: PMNode): DecorationSet {
    const decorations: Decoration[] = [];
    doc.descendants((node, pos) => {
      if (node.type.name !== "paragraph" && node.type.name !== "heading") return;
      const pid = String(node.attrs.pid ?? "");
      if (!pid) return;
      const tokens = tokensByPid.get(pid);
      if (!tokens || tokens.length === 0) return;
      const units = unitsForParagraph(tokens, unitOptions(), node.content.size);
      for (const unit of units) {
        registerSymbol(unit.key, unit.token);
        const classes = ["caa-unit"];
        if (unit.locked) classes.push("caa-unit--locked");
        if (unit.approximate) classes.push("caa-unit--approximate");
        if (unit.neural) classes.push("caa-unit--neural");
        if (unit.composition) classes.push("caa-unit--composition");
        if (unit.token.modifiers?.negation) classes.push("caa-unit--negation");
        if (
          selectedUnit &&
          selectedUnit.pid === pid &&
          selectedUnit.index === unit.token.index
        ) {
          classes.push("caa-unit--selected");
        }
        if (appliedKey === `${pid}:${unit.token.index}`) {
          classes.push("caa-unit--applied");
        }
        const attrs: Record<string, string> = {
          class: classes.join(" "),
          "data-caa-pid": pid,
          "data-caa-index": String(unit.token.index),
          "data-caa-symbol": unit.key,
          "data-marker": unit.marker,
          title: unitTitle(unit.token),
        };
        decorations.push(
          Decoration.inline(pos + 1 + unit.start, pos + 1 + unit.end, attrs)
        );
      }
    });
    flushSymbolRules();
    return DecorationSet.create(doc, decorations);
  }

  /// Richiede un ridisegno delle decorazioni senza toccare il documento.
  /// I frame sono coalescenti: una raffica di token non causa N transazioni.
  let decorationFrame: number | null = null;
  function refreshDecorations(): void {
    if (!view || decorationFrame !== null) return;
    decorationFrame = requestAnimationFrame(() => {
      decorationFrame = null;
      if (!view) return;
      const tr = view.state.tr
        .setMeta(decorationsKey, true)
        .setMeta("addToHistory", false);
      view.dispatch(tr);
    });
  }

  function unitAtEvent(event: Event): { pid: string; token: CaaToken } | null {
    const target = (event.target as Element | null)?.closest?.(
      ".caa-unit"
    ) as HTMLElement | null;
    if (!target) return null;
    const pid = target.dataset.caaPid ?? "";
    const index = Number(target.dataset.caaIndex ?? Number.NaN);
    if (!pid || !Number.isFinite(index)) return null;
    const token = tokensByPid.get(pid)?.find((item) => item.index === index);
    return token ? { pid, token } : null;
  }

  /// Un clic sul pittogramma apre il pannello senza rubare la selezione al
  /// testo: non si chiama preventDefault, quindi il cursore può ancora essere
  /// posizionato dentro la parola. Il contesto (tasto destro) apre il menu.
  let suppressSelectionSyncUntil = 0;

  const unitsPlugin = new Plugin({
    key: decorationsKey,
    props: {
      decorations: (state) => buildDecorations(state.doc),
      handleDOMEvents: {
        click: (_current, event) => {
          const found = unitAtEvent(event);
          if (!found) return false;
          lastTextSelectionKey = `${found.pid}:${found.token.index}:${found.token.surface}`;
          suppressSelectionSyncUntil = performance.now() + 200;
          onSelectToken(found.pid, found.token);
          return false;
        },
        contextmenu: (_current, event) => {
          const found = unitAtEvent(event);
          if (!found) return false;
          event.preventDefault();
          lastTextSelectionKey = `${found.pid}:${found.token.index}:${found.token.surface}`;
          suppressSelectionSyncUntil = performance.now() + 200;
          onSelectToken(found.pid, found.token);
          onTokenMenu(found.pid, found.token, { x: event.clientX, y: event.clientY });
          return true;
        },
      },
    },
  });

  // La selezione testuale è la fonte principale della scelta: un clic su una
  // parola senza pittogramma deve aprire il pannello, non essere ignorato.
  // Si sincronizza solo dopo un gesto dell'utente (mouseup o frecce), mai a
  // ogni tasto: altrimenti il pannello cambierebbe durante la digitazione.
  let lastTextSelectionKey = "";
  // Ultimo intervallo selezionato (offset nel blocco): serve ai comandi
  // «Unisci» anche dopo che il focus è passato al Ribbon.
  let lastBlockRange: { pid: string; from: number; to: number } | null = null;
  // Solo il pittogramma appena applicato riceve l'animazione di comparsa:
  // la digitazione normale non deve animare ogni chip.
  let appliedKey = "";

  function flashApplied(pid: string, index: number) {
    const key = `${pid}:${index}`;
    appliedKey = key;
    window.setTimeout(() => {
      if (appliedKey === key) {
        appliedKey = "";
        refreshDecorations();
      }
    }, 240);
  }

  let lastFormatting = "";

  function reportFormatting() {
    if (!view || !onFormattingChange) return;
    const state = view.state;
    const marks = state.storedMarks ?? state.selection.$from.marks();
    const has = (name: string) => marks.some((mark) => mark.type.name === name);
    const style = marks.find((mark) => mark.type.name === "text_style");
    const parent = state.selection.$from.parent;
    let inList = false;
    for (let depth = state.selection.$from.depth; depth > 0; depth -= 1) {
      const node = state.selection.$from.node(depth);
      if (node.type.name === "bullet_list" || node.type.name === "ordered_list") {
        inList = true;
      }
    }
    const next = {
      bold: has("strong"),
      italic: has("em"),
      underline: has("underline"),
      strike: has("strike"),
      highlight: has("highlight"),
      color: style?.attrs.color ?? null,
      fontSize: style?.attrs.font_size ?? null,
      align: (parent.attrs.align as string | null) ?? null,
      heading: parent.type.name === "heading" ? Number(parent.attrs.level) : null,
      indent: Number(parent.attrs.indent ?? 0),
      lineHeight: (parent.attrs.line_height as string | null) ?? null,
      paragraphBorder: Boolean(parent.attrs.border),
      inTable: isInTable(state),
      inList,
      canUndo: undoDepth(state) > 0,
      canRedo: redoDepth(state) > 0,
    };
    const signature = JSON.stringify(next);
    if (signature === lastFormatting) return;
    lastFormatting = signature;
    onFormattingChange(next);
  }

  function selectionFromView(current: EditorView) {
    reportFormatting();
    const { from, to } = current.state.selection;
    const resolved = current.state.doc.resolve(from);
    let depth = resolved.depth;
    while (
      depth > 0 &&
      resolved.node(depth).type.name !== "paragraph" &&
      resolved.node(depth).type.name !== "heading"
    ) {
      depth -= 1;
    }
    if (depth === 0) return;
    const block = resolved.node(depth);
    const pid = String(block.attrs.pid ?? "");
    if (!pid) return;
    const start = resolved.start(depth);
    const end = Math.min(to, resolved.end(depth));
    lastBlockRange = { pid, from: from - start, to: end - start };
    const tokens = (tokensByPid.get(pid) ?? []).filter(
      (token) => !token.is_punct && token.span > 0
    );
    const token = tokenForSelection(tokens, from - start, end - start);
    if (!token) return;
    const key = `${pid}:${token.index}:${token.surface}`;
    const activeKey = selectedUnit ? `${selectedUnit.pid}:${selectedUnit.index}` : "";
    // La guardia evita solo di ripetere la stessa selezione già mostrata.
    // Se il pannello è su un'altra unità (per esempio dopo un clic sul chip),
    // il clic sulla parola deve comunque aggiornarlo.
    if (key === lastTextSelectionKey && activeKey === `${pid}:${token.index}`) return;
    lastTextSelectionKey = key;
    onSelectToken(pid, token);
  }

  const selectionSyncPlugin = new Plugin({
    props: {
      handleDOMEvents: {
        keydown: (_current, event) => {
          lastKeyAt = performance.now();
          if (predictions.length && event.key === "Escape") {
            clearPredictions();
            event.preventDefault();
            return true;
          }
          const index = predictionShortcut(event, predictionModifier);
          if (index >= 0 && acceptPrediction(index)) {
            event.preventDefault();
            return true;
          }
          if (predictions.length && event.key === "Tab" && !event.shiftKey && predictionBar) {
            predictionBar.querySelector("button")?.focus();
            event.preventDefault();
            return true;
          }
          return false;
        },
        compositionstart: () => {
          clearPredictions();
          return false;
        },
        focus: () => {
          schedulePredictions();
          return false;
        },
        blur: (_current, event) => {
          if (!predictionBar?.contains(event.relatedTarget as Node | null)) clearPredictions();
          return false;
        },
        mouseup: (current) => {
          // Dopo il click ProseMirror ha già aggiornato la selezione. Un clic
          // sul pittogramma non deve essere sovrascritto dalla sincronizzazione
          // testuale, che altrimenti riaprirebbe un'altra unità.
          window.setTimeout(() => {
            if (performance.now() < suppressSelectionSyncUntil) return;
            selectionFromView(current);
          }, 0);
          return false;
        },
        keyup: (current, event) => {
          if (
            [
              "ArrowLeft",
              "ArrowRight",
              "ArrowUp",
              "ArrowDown",
              "Home",
              "End",
              "PageUp",
              "PageDown",
            ].includes(event.key)
          ) {
            selectionFromView(current);
          }
          return false;
        },
      },
    },
  });

  function completionTarget() {
    if (!view || view.composing) return null;
    const selection = view.state.selection;
    if (!(selection instanceof TextSelection) || !selection.empty) return null;
    const head = selection.$head;
    if (!head.parent.isTextblock) return null;
    const before = head.parent.textBetween(0, head.parentOffset, "\n", "\ufffc");
    const after = head.parent.textBetween(head.parentOffset, head.parent.content.size, "\n", "\ufffc");
    const prefix = before.match(/[\p{L}\p{M}]+(?:['’\-][\p{L}\p{M}]+)*$/u)?.[0] ?? "";
    if (prefix.length < 2) return null;
    const suffix = after.match(/^(?:['’\-]?[\p{L}\p{M}]+)*/u)?.[0] ?? "";
    return {
      doc: view.state.doc,
      from: head.pos - prefix.length,
      to: head.pos + suffix.length,
      head: head.pos,
      prefix,
      fullWord: prefix + suffix,
      pid: String(head.parent.attrs.pid ?? ""),
      offset: head.parentOffset - prefix.length,
      context: before.slice(0, -prefix.length).split(/[.!?\n]/).pop()?.trim().slice(-240) ?? "",
    };
  }

  function clearPredictions() {
    if (predictionTimer) clearTimeout(predictionTimer);
    predictionTimer = null;
    predictionSeq++;
    predictionTarget = null;
    predictionInteraction = false;
    predictions = [];
  }

  function schedulePredictions() {
    clearPredictions();
    if (!predictiveSuggestions || !view?.hasFocus()) return;
    const target = completionTarget();
    if (!target) return;
    predictionTarget = target;
    const request = predictionSeq;
    predictionTimer = setTimeout(() => void loadPredictions(target, request), 120);
  }

  async function loadPredictions(target: NonNullable<typeof predictionTarget>, request: number) {
    if (!view || request !== predictionSeq) return;
    const show = (items: typeof predictions) => {
      if (!view || request !== predictionSeq || !view.hasFocus() || predictionInteraction) return;
      const caret = view.coordsAtPos(target.head);
      const frame = editorFrame.getBoundingClientRect();
      const scale = frame.width / (editorFrame.offsetWidth || 1) || 1;
      predictionPosition = {
        x: Math.max(0, Math.min((caret.left - frame.left) / scale, editorFrame.offsetWidth - 310)),
        y: (caret.top - frame.top) / scale,
      };
      predictions = items.slice(0, 3);
    };
    const localWords = view.state.doc.textBetween(Math.max(0, target.from - 2048), target.from, " ");
    const candidatesFor = (symbols: Alternative[]) =>
      predictionWords(target.prefix, localWords, symbols.map(({ label }) => label))
        .filter((word) => word !== wordKey(target.fullWord))
        .filter((word) => showExplicitSymbols || !isExplicitContent(word))
        .map((word) => ({ word, symbol: symbols.find((symbol) => wordKey(symbol.label) === word) }));
    show(candidatesFor([]));
    if (!isTauri()) return;
    let symbols: Alternative[] = [];
    try {
      const page = await api.searchSymbols(target.prefix, 32, 0, packId, commercialOnly);
      symbols = page.items.filter((item) => showExplicitSymbols || !isExplicitContent(item.label, item.meaning));
    } catch {
      // I completamenti del lessico funzionano anche senza un indice locale.
    }
    if (request !== predictionSeq) return;
    const candidates = candidatesFor(symbols);
    show(candidates);
    if (!target.context || !horizon || candidates.length < 2 || !(await decisionUsable()) || request !== predictionSeq) return;
    const response = await classify({
      task: "semantic_search_ranking",
      input: { text: `${target.context} ${target.prefix}…` },
      candidates: candidates.map(({ word }) => ({
        id: word, label: word,
        hypothesis: `Il testo continua in modo naturale così: «${target.context} ${word}».`,
      })),
      context: { cancel_key: predictionKey },
      options: { mode: "suggest", multi_label: false, priority: "low", timeout_ms: 3500 },
    });
    if (!response || !isNeuralMethod(response.metadata.method)) return;
    const [best, second] = response.ranked_candidates;
    // Il completamento resta un invito da confermare: il margine serve solo
    // a non far oscillare l'ordine locale quando i punteggi sono quasi pari.
    if (!best || !second || best.score - second.score < 0.015) return;
    const ranked = response.ranked_candidates.flatMap(({ id }) =>
      candidates.filter(({ word }) => word === id)
    );
    if (ranked.length) show(ranked);
  }

  function acceptPrediction(index: number): boolean {
    const target = predictionTarget;
    const item = predictions[index];
    if (!item || !target || !view || view.composing || view.state.doc !== target.doc ||
      !view.state.selection.empty || view.state.selection.head !== target.head) return false;
    const prefix = target.prefix;
    const word = prefix === prefix.toLocaleUpperCase("it")
      ? item.word.toLocaleUpperCase("it")
      : prefix[0] === prefix[0].toLocaleUpperCase("it")
        ? item.word[0].toLocaleUpperCase("it") + item.word.slice(1)
        : item.word;
    const tr = closeHistory(view.state.tr.insertText(word, target.from, target.to)).scrollIntoView();
    acceptedPrediction = autoEnabled && item.symbol
      ? { doc: tr.doc, pid: target.pid, start: target.offset, word, symbol: $state.snapshot(item.symbol) }
      : null;
    clearPredictions();
    view.dispatch(tr);
    view.focus();
    return true;
  }

  function ensurePids(state: EditorState): EditorState {
    const targets: { pos: number; attrs: Record<string, unknown> }[] = [];
    state.doc.descendants((node, pos) => {
      if (
        (node.type.name === "paragraph" || node.type.name === "heading") &&
        !node.attrs.pid
      ) {
        targets.push({ pos, attrs: { ...node.attrs, pid: newPid() } });
      }
    });
    if (targets.length === 0) return state;
    const tr = state.tr;
    for (const target of targets) tr.setNodeMarkup(target.pos, null, target.attrs);
    return state.apply(tr);
  }

  function initialDoc() {
    return schema.node("doc", null, [
      schema.node("paragraph", { pid: newPid() }, []),
    ]);
  }

  function asRanges(value: unknown): { start: number; end: number }[] {
    if (!Array.isArray(value)) return [];
    return value
      .filter((item) => item && typeof item === "object")
      .map((item) => ({
        start: Number((item as { start?: unknown }).start ?? 0),
        end: Number((item as { end?: unknown }).end ?? 0),
      }))
      .filter((range) => range.start < range.end);
  }

  function collectParagraphs(): ParagraphInfo[] {
    if (!view) return [];
    const out: ParagraphInfo[] = [];
    view.state.doc.descendants((node) => {
      if (node.type.name === "paragraph" || node.type.name === "heading") {
        out.push({
          pid: String(node.attrs.pid ?? "detached"),
          text: node.textContent,
          style: node.type.name === "heading" ? "heading" : "paragraph",
          merges: asRanges(node.attrs.caa_merges),
          splits: asRanges(node.attrs.caa_splits),
        });
      }
    });
    return out;
  }

  function options(paragraph: ParagraphInfo) {
    return {
      intensity,
      mode,
      document_key: documentKey,
      commercial_only: commercialOnly,
      pack_id: packId,
      paragraph_id: paragraph.pid,
      symbolize_articles: symbolizeArticles,
      symbolize_prepositions: symbolizePrepositions,
      symbolize_conjunctions: symbolizeConjunctions,
      manual_units: paragraph.merges,
      split_ranges: paragraph.splits,
      profile_id: profileId,
    };
  }

  /// Arricchimento automatico con ARASAAC. Parte solo dopo l'analisi locale,
  /// in background: il testo resta subito scrivibile. Le parole sono singole,
  /// minuscole e ripulite; nomi propri, frasi, numeri, email e URL restano fuori.
  async function ensureOnlineSymbols() {
    if (!onlineAutoInsert || !autoEnabled || mode === "testo" || !isTauri() || onlineBusy) {
      return;
    }
    const words = new Set<string>();
    const pidsByWord = new Map<string, Set<string>>();
    const normalize = (value: string) =>
      value
        .toLocaleLowerCase("it")
        .normalize("NFD")
        .replace(/[\u0300-\u036f]/g, "")
        .trim();
    for (const [pid, tokens] of tokensByPid) {
      for (const token of tokens) {
        if (
          token.is_punct ||
          token.is_function ||
          token.composition.length > 0 ||
          token.locked ||
          token.strategy === "manual"
        ) {
          continue;
        }
        const surface = token.surface.trim();
        // Priorità ARASAAC: anche un simbolo locale non ARASAAC viene
        // affiancato/cercato online; un simbolo con etichetta diversa dalla
        // parola (es. «amare» per «volare») è un candidato alla sostituzione.
        if (token.symbol_id) {
          const label = normalize(token.symbol_label ?? token.concept_label ?? "");
          const word = normalize(surface);
          const lemma = normalize(token.lemma ?? "");
          const labelMatches = label.length > 0 && (label === word || label === lemma);
          // Copie ARASAAC o personali già esatte: niente rete.
          if ((token.pack_id === "arasaac" || token.pack_id === "personal") && labelMatches) {
            continue;
          }
        }
        const lower = surface.toLocaleLowerCase("it");
        // Le parole con maiuscola iniziale possono essere nomi propri:
        // l'inserimento automatico non li invia alla rete.
        if (!surface || surface !== lower) continue;
        if (lower.length < 2 || lower.length > 40) continue;
        if (!/^[\p{L}][\p{L}'’\-]*$/u.test(lower)) continue;
        if (onlineAttempted.has(lower)) continue;
        words.add(lower);
        if (!pidsByWord.has(lower)) pidsByWord.set(lower, new Set());
        pidsByWord.get(lower)?.add(pid);
      }
    }
    const pending = [...words].slice(0, 6);
    if (pending.length === 0) return;
    for (const word of pending) onlineAttempted.add(word);
    onlineBusy = true;
    try {
      const exact = await api.ensureOnlineSymbols(pending);
      const remaining = pending.filter((word) => !exact.includes(word));
      // Se ARASAAC non ha un'etichetta esatta, si importa comunque il primo
      // pittogramma ARASAAC disponibile per la parola: la scrittura continua
      // con un simbolo, poi l'utente può scegliere un'alternativa migliore.
      const filled = remaining.length > 0 ? await api.onlineAutoFill(remaining) : [];
      const saved = [...exact, ...filled];
      if (saved.length > 0) {
        // I simboli sono ora nel database: la prossima analisi li trova per
        // etichetta esatta. Si invalidano solo i paragrafi coinvolti, non
        // l'intero documento, per non innescare rianalisi inutili.
        let touched = false;
        for (const word of saved) {
          for (const pid of pidsByWord.get(word) ?? []) {
            analyzedSignature.delete(pid);
            touched = true;
          }
        }
        if (touched) setTimeout(() => schedule(60), 0);
      }

      // Le parole ancora senza simbolo passano al ripiego automatico:
      // sinonimi italiani → Global Symbols → sinonimi inglesi. La pausa
      // lascia finire la digitazione e tiene il processo fuori dal percorso
      // critico; se l'utente continua a scrivere, i token vengono ricontrollati.
      const unresolved = pending.filter((word) => !saved.includes(word));
      if (unresolved.length > 0) {
        await new Promise((resolve) => window.setTimeout(resolve, 1200));
        const resolved = await api.resolveMissingSymbols(unresolved);
        let touched = false;
        for (const entry of resolved) {
          const alternative = entry.alternative;
          // Un contenuto esplicito non deve arrivare al documento quando
          // l'utente li ha disattivati: il filtro vale anche per i ripieghi
          // automatici, non solo per i simboli già presenti.
          if (
            !showExplicitSymbols &&
            isExplicitContent(alternative.label, alternative.meaning, entry.word)
          ) {
            continue;
          }
          let mediaSvg = alternative.svg;
          let mediaImage = alternative.image;
          if (!mediaSvg && !mediaImage && alternative.symbol_id) {
            try {
              const hydrated = await api.hydrateSymbols([alternative.symbol_id]);
              const value = hydrated[alternative.symbol_id];
              if (value) {
                if (value.startsWith("data:")) mediaImage = value;
                else mediaSvg = value;
              }
            } catch {
              /* file non disponibile: resta il segnaposto */
            }
          }
          for (const pid of pidsByWord.get(entry.word) ?? []) {
            const tokens = tokensByPid.get(pid) ?? [];
            let pidTouched = false;
            const next = tokens.map((token) => {
              if (
                token.symbol_id ||
                token.locked ||
                normalize(token.surface) !== entry.word
              ) {
                return token;
              }
              pidTouched = true;
              return {
                ...token,
                symbol_id: alternative.symbol_id,
                pack_id: alternative.pack_id,
                svg: mediaSvg ?? null,
                image: mediaImage ?? null,
                symbol_label: alternative.label,
                concept_id: alternative.concept_id ?? token.concept_id,
                concept_label: alternative.label,
                meaning: alternative.meaning,
                strategy: "related",
                locked: false,
                confidence: 0.35,
                approximate: true,
              };
            });
            if (!pidTouched) continue;
            tokensByPid.set(pid, next);
            refreshDecorations();
            touched = true;
          }
        }
        if (touched) {
          onAnalyzed(new Map(tokensByPid));
        }
      }
    } catch {
      // La rete è facoltativa: un errore non interrompe la scrittura.
    } finally {
      onlineBusy = false;
    }
  }

  async function analyzeAll() {
    if (!view) return;
    if (analyzing) {
      queued = true;
      return;
    }
    const run = ++analyzeSeq;
    analyzing = true;
    onAnalysisState?.(true);
    const startedAt = performance.now();
    try {
      let paragraphs = collectParagraphs();
      // Il paragrafo in cui si sta scrivendo viene analizzato per primo: in un
      // documento lungo il pittogramma della parola corrente non deve aspettare
      // tutti i paragrafi precedenti.
      const activePid = activeParagraphPid();
      if (activePid) {
        paragraphs = [
          ...paragraphs.filter((paragraph) => paragraph.pid === activePid),
          ...paragraphs.filter((paragraph) => paragraph.pid !== activePid),
        ];
      }
      if (!autoEnabled) {
        // I token restano in memoria: le scelte manuali devono poter essere
        // mostrate e modificate anche con la CAA automatica spenta.
        refreshDecorations();
        return;
      }
      let budget = 60;
      for (const paragraph of paragraphs) {
        if (budget <= 0) {
          queued = true;
          break;
        }
        if (!paragraph.text.trim()) {
          analyzedSignature.set(paragraph.pid, "");
          tokensByPid.set(paragraph.pid, []);
          continue;
        }
        const signature = signatureFor(paragraph);
        if (analyzedSignature.get(paragraph.pid) === signature) continue;
        budget -= 1;
        try {
          const result = isTauri()
            ? await api.symbolizeParagraph(paragraph.text, options(paragraph))
            : await webSymbolizeParagraph(
                paragraph.text,
                paragraph.pid,
                (get(language) === "en-GB" ? "en" : "it") as SymbolLanguage
              );
          // Una risposta arrivata dopo che il testo è cambiato non deve
          // sovrascrivere la versione nuova.
          if (run !== analyzeSeq) return;
          const current = collectParagraphs().find((item) => item.pid === paragraph.pid);
          if (!current || signatureFor(current) !== signature) continue;
          analyzedSignature.set(paragraph.pid, signature);
          tokensByPid.set(paragraph.pid, mergeWebOverrides(paragraph.pid, result.tokens));
          const accepted = acceptedPrediction;
          if (accepted && accepted.pid === paragraph.pid) {
            acceptedPrediction = null;
            const token = result.tokens.find((item) =>
              item.start === accepted.start && item.surface === accepted.word
            );
            if (view?.state.doc === accepted.doc && token) {
              const { symbol } = accepted;
              if (!token.alternatives.some((item) => item.symbol_id === symbol.symbol_id)) {
                token.alternatives.push(symbol);
              }
              applyAutomaticSymbols([{ pid: paragraph.pid, index: token.index, alternative: symbol }], false);
            }
          }
          assignMissingCandidates(paragraph.pid);
          refreshDecorations();
        } catch (error) {
          if (run !== analyzeSeq) return;
          analyzedSignature.set(paragraph.pid, signature);
          const message = error instanceof Error ? error.message : String(error);
          if (!message.includes("Anteprima browser")) onError(message);
        }
      }
      if (run !== analyzeSeq) return;
      onAnalyzed(new Map(tokensByPid));
      if (view?.hasFocus()) selectionFromView(view);
      refreshDecorations();
      scheduleRefine();
      scheduleHorizonRerank();
      void ensureOnlineSymbols();
    } finally {
      analyzing = false;
      if (run === analyzeSeq) {
        analysisRuns += 1;
        lastAnalysisMs = performance.now() - startedAt;
        onAnalysisState?.(false);
        reportMetrics();
      }
      if (queued) {
        queued = false;
        schedule(80);
      }
    }
  }

  /// Paragrafo della selezione corrente, per dare priorità alla parola che si
  /// sta scrivendo.
  function activeParagraphPid(): string | null {
    const selection = view?.state.selection;
    const node = selection?.$from.parent;
    const pid = node?.attrs?.pid;
    return typeof pid === "string" && pid ? pid : null;
  }

  function schedule(delay = Math.min(analysisDebounceMs, 180)) {
    // Ogni nuovo testo invalida le risposte in volo: il risultato vecchio
    // verrà scartato anche se arriva dopo.
    analyzeSeq += 1;
    if (refineTimer) {
      clearTimeout(refineTimer);
      refineTimer = null;
    }
    void cancelCurrentRefine();
    onAnalysisState?.(true);
    if (debounce) clearTimeout(debounce);
    debounce = setTimeout(() => {
      debounce = null;
      void analyzeAll();
    }, Math.max(40, delay));
  }

  function cancelCurrentRefine() {
    const key = refineRequestId;
    refineRequestId = "";
    if (key && isTauri()) {
      return api.cancelRefine(key).catch(() => undefined);
    }
    return Promise.resolve();
  }

  /// Passata neurale facoltativa: parte dopo una breve pausa di scrittura, senza
  /// bloccare la digitazione. Ogni nuova analisi annulla la passata precedente; il
  /// risultato si applica solo se il testo non è cambiato.
  function scheduleRefine(delay = refineDebounceMs) {
    if (refineTimer) clearTimeout(refineTimer);
    refineTimer = setTimeout(() => {
      refineTimer = null;
      void refineAll();
    }, Math.max(120, delay));
  }

  async function refineAll() {
    if (!autoEnabled || !neural || !isTauri() || !view) return;
    const seq = ++refineSeq;
    onAnalysisState?.(true);
    const startedAt = performance.now();
    try {
      for (const paragraph of collectParagraphs()) {
        if (seq !== refineSeq) return;
        const text = paragraph.text.trim();
        // Basta un testo con almeno tre parole: aspettare il punto finale
        // significava non vedere mai la correzione contestuale mentre si scrive.
        if (!text || text.split(/\s+/).filter(Boolean).length < 3) continue;
        const signature = signatureFor(paragraph);
        if (refinedSignature.get(paragraph.pid) === signature) continue;
        const requestId = `${paragraph.pid}:${seq}`;
        refineRequestId = requestId;
        try {
          const result = await api.refineParagraph(paragraph.text, options(paragraph), requestId);
          if (seq !== refineSeq) return;
          const current = collectParagraphs().find((item) => item.pid === paragraph.pid);
          if (!current || signatureFor(current) !== signature) continue;
          refinedSignature.set(paragraph.pid, signature);
          tokensByPid.set(paragraph.pid, result.tokens.map((token) => {
            const live = tokensByPid.get(paragraph.pid)?.find((item) =>
              token.unit_key ? item.unit_key === token.unit_key :
                item.index === token.index && item.surface === token.surface
            );
            return live?.locked || live?.strategy === "manual" ? live : token;
          }));
          assignMissingCandidates(paragraph.pid);
          refreshDecorations();
          onAnalyzed(new Map(tokensByPid));
          scheduleHorizonRerank();
        } catch {
          // Modello assente, richiesta annullata o testo superato: resta valida
          // la scelta lessicale, senza avvisi e senza toccare il documento.
          if (seq !== refineSeq) return;
          refinedSignature.set(paragraph.pid, signature);
        } finally {
          if (refineRequestId === requestId) refineRequestId = "";
        }
      }
    } finally {
      if (seq === refineSeq) {
        lastAnalysisMs = performance.now() - startedAt;
        onAnalysisState?.(false);
        reportMetrics();
      }
    }
  }

  // Horizon reranking: unico scheduler della digitazione.
  //
  // Regole (docs/PLAN_HORIZON.md §1):
  // - solo `decision.action == "apply"` cambia il documento; `suggest` resta
  //   nel pannello;
  // - la chiave è `unit_key`, stabile anche quando la digitazione sposta gli
  //   indici delle parole successive;
  // - una firma di frase e candidati evita di ripetere la stessa inferenza;
  // - prima di applicare si rilegge il documento: testo, blocco, candidati e
  //   frase devono essere ancora quelli della richiesta, altrimenti la
  //   risposta è obsoleta e viene scartata.
  function scheduleHorizonRerank(delay = 1200) {
    if (!autoEnabled || !horizon || !isTauri()) return;
    if (horizonTimer) clearTimeout(horizonTimer);
    horizonTimer = setTimeout(() => void runHorizonRerank(), delay);
  }

  function horizonCandidates(token: CaaToken): { id: string; label: string }[] {
    const seen = new Set<string>();
    const candidates: { id: string; label: string }[] = [];
    const add = (id: string | null, label: string | null, meaning?: string | null) => {
      if (!id || seen.has(id) || (!showExplicitSymbols && isExplicitContent(id, label, meaning))) return;
      seen.add(id);
      candidates.push({ id, label: (meaning || label || id).trim() || id });
    };
    for (const alternative of token.alternatives) {
      add(alternative.symbol_id, alternative.label, alternative.meaning);
    }
    add(token.symbol_id, token.symbol_label ?? token.surface, token.meaning);
    return candidates.sort((a, b) => a.id.localeCompare(b.id));
  }

  function assignMissingCandidates(pid: string) {
    const entries = (tokensByPid.get(pid) ?? []).flatMap((token) => {
      if (token.symbol_id || token.composition.length || token.is_punct || token.is_function) return [];
      const alternative = token.alternatives.find((item) =>
        showExplicitSymbols || !isExplicitContent(item.label, item.meaning, item.symbol_id)
      );
      return alternative ? [{ pid, index: token.index, alternative }] : [];
    });
    applyAutomaticSymbols(entries, false);
  }

  function horizonSentence(tokens: CaaToken[], sentenceIndex: number): string {
    return tokens
      .filter((item) => item.sentence_index === sentenceIndex && !item.is_punct)
      .map((item) => item.surface)
      .join(" ")
      .trim();
  }

  async function runHorizonRerank() {
    horizonTimer = null;
    if (horizonRunning || !autoEnabled || !horizon || !isTauri()) return;
    horizonRunning = true;
    let processed = 0;
    const key = documentKey;
    const run = analyzeSeq;
    try {
      if (!(await decisionUsable()) || key !== documentKey) return;
      const active = activeParagraphPid();
      const byPid = new Map(collectParagraphs().map((paragraph) => [paragraph.pid, paragraph]));
      const paragraphs = [...tokensByPid].sort(([a], [b]) => Number(b === active) - Number(a === active));
      outer: for (const [pid, tokens] of paragraphs) {
        const paragraph = byPid.get(pid);
        if (!paragraph || analyzedSignature.get(pid) !== signatureFor(paragraph)) continue;
        const paragraphSignature = signatureFor(paragraph);
        for (const token of tokens) {
          if (key !== documentKey || run !== analyzeSeq || !autoEnabled || !horizon) break outer;
          if (processed >= 6) break outer;
          if (token.locked || token.strategy === "manual" || token.hidden || token.is_punct || token.is_function) continue;
          const unit = token.unit_key || `${pid}:${token.index}`;
          const candidates = horizonCandidates(token);
          if (candidates.length < 2) continue;
          const sentence = horizonSentence(tokens, token.sentence_index) || token.surface;
          const signature = `${sentence}\u0000${JSON.stringify(candidates)}`;
          if (horizonSignatures.get(unit) === signature) continue;
          // Segnata subito: un contesto identico non si richiede due volte,
          // nemmeno se la risposta arriva vuota o in errore.
          horizonSignatures.set(unit, signature);
          processed += 1;
          const response = await classify({
            task: "pictogram_disambiguation",
            input: {
              text: sentence,
              target: {
                text: token.surface,
                start: 0,
                end: charLength(token.surface),
              },
            },
            candidates,
            context: {
              element_id: `${documentKey}:${unit}`,
              cancel_key: `${documentKey}:${unit}`,
              document_revision: token.sentence_index,
            },
            options: {
              mode: "suggest",
              multi_label: false,
              priority: "medium",
              timeout_ms: 8000,
            },
          });
          const selected = response?.selected_candidate_id;
          if (!selected || !isNeuralMethod(response.metadata.method) ||
            key !== documentKey || run !== analyzeSeq || !autoEnabled || !horizon) continue;
          const latestParagraph = collectParagraphs().find((item) => item.pid === pid);
          if (!latestParagraph || signatureFor(latestParagraph) !== paragraphSignature) continue;
          // Rilettura dello stato vivo: una risposta tardiva non deve
          // sovrascrivere una scelta manuale o un'altra analisi.
          const currentTokens = tokensByPid.get(pid);
          const current = currentTokens?.find(
            (item) => (item.unit_key || `${pid}:${item.index}`) === unit
          );
          if (
            !currentTokens ||
            !current ||
            current.surface !== token.surface ||
            current.hidden ||
            current.locked ||
            current.strategy === "manual" ||
            current.symbol_id === selected
          ) {
            continue;
          }
          if (horizonSentence(currentTokens, current.sentence_index) !== sentence) continue;
          if (JSON.stringify(horizonCandidates(current)) !== JSON.stringify(candidates)) continue;
          const alternative = current.alternatives.find(
            (item) => item.symbol_id === selected
          );
          if (!alternative) continue;
          applyAutomaticSymbols([{ pid, index: current.index, alternative }]);
        }
      }
    } finally {
      horizonRunning = false;
      if (processed >= 6 || (view && (key !== documentKey || run !== analyzeSeq))) scheduleHorizonRerank(500);
    }
  }

  /// Invio: nuova voce negli elenchi, nuovo paragrafo altrove. Non invia
  /// prompt né conferma suggerimenti: il cursore va semplicemente a capo.
  /// I mark (dimensione, colore, grassetto…) restano attivi nel nuovo
  /// blocco: senza questo ProseMirror li azzera all'inizio del paragrafo,
  /// perché non c'è testo precedente da cui ereditarli (effetto percepito
  /// come «la dimensione non resta quando vado a capo»).
  function splitBlockOrList(state: EditorState, dispatch?: (tr: Transaction) => void) {
    const marks = state.storedMarks ?? state.selection.$from.marks();
    const split =
      splitListItem(schema.nodes.list_item)(state, dispatch) || splitBlock(state, dispatch);
    if (split && dispatch && view && marks.length > 0) {
      const tr = view.state.tr.setStoredMarks(
        marks.map((mark) => mark.type.create(mark.attrs))
      );
      dispatch(tr);
    }
    return split;
  }

  /// Plugin comuni a tutti gli stati dell'editor: caricare un documento o
  /// importare testo non deve perdere scorciatoie e sincronizzazione selezione.
  function editorPlugins() {
    return [
      history(),
      unitsPlugin,
      selectionSyncPlugin,
      keymap({
        "Mod-z": undo,
        "Mod-y": redo,
        "Shift-Mod-z": redo,
        "Mod-b": toggleMark(schema.marks.strong),
        "Mod-i": toggleMark(schema.marks.em),
        "Mod-u": toggleMark(schema.marks.underline),
        "Mod-Shift-x": toggleMark(schema.marks.strike),
        "Mod-a": selectAll,
        Enter: splitBlockOrList,
        Tab: sinkListItem(schema.nodes.list_item),
        "Shift-Tab": liftListItem(schema.nodes.list_item),
      }),
      keymap(baseKeymap),
    ];
  }

  onMount(() => {
    loadWebOverrides();
    let state = EditorState.create({
      doc: initialDoc(),
      plugins: editorPlugins(),
    });
    state = ensurePids(state);

    view = new EditorView(host, {
      state,
      dispatchTransaction(transaction) {
        const updateStarted = performance.now();
        const next = view!.state.apply(transaction);
        view!.updateState(next);
        if (transaction.docChanged) {
          const withIds = ensurePids(view!.state);
          if (withIds !== view!.state) view!.updateState(withIds);
          onDocChanged?.();
          schedule();
        }
        if (transaction.docChanged || transaction.selectionSet) schedulePredictions();
        reportFormatting();
        const elapsed = performance.now() - updateStarted;
        updateSamples.push(elapsed);
        if (updateSamples.length > 200) updateSamples.shift();
        if (lastKeyAt) {
          inputSamples.push(performance.now() - lastKeyAt);
          if (inputSamples.length > 200) inputSamples.shift();
          lastKeyAt = 0;
          // Il reporting avviene al massimo una volta ogni 40 transazioni per
          // non aggiungere lavoro al percorso di battitura.
          if (updateSamples.length % 40 === 0) reportMetrics();
        }
      },
      attributes: {
        class: "ProseMirror editor",
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": "Documento CAA",
        spellcheck: "true",
      },
    });

    // Lacune di frame superiori a 120 ms indicano un blocco percepibile
    // dell'interfaccia. Sono misurate nel WebView, non dedotte.
    let frameHandle = 0;
    let lastFrame = performance.now();
    const watchFrames = () => {
      const now = performance.now();
      if (document.visibilityState === "visible" && now - lastFrame > 120) {
        longTasks += 1;
        longestTaskMs = Math.max(longestTaskMs, now - lastFrame);
      }
      lastFrame = now;
      frameHandle = requestAnimationFrame(watchFrames);
    };
    frameHandle = requestAnimationFrame(watchFrames);

    reportFormatting();
    schedule(30);
    // Horizon Large impiega secondi al primo caricamento: anticiparlo evita
    // che la prima richiesta scada per timeout e che il risultato venga
    // scartato. La funzione è condivisa e silenziosa.
    if (horizon && isTauri()) void warmupDecisionModel();
    return () => {
      clearPredictions();
      if (horizonTimer) clearTimeout(horizonTimer);
      analyzeSeq++;
      cancelAnimationFrame(frameHandle);
      if (decorationFrame !== null) cancelAnimationFrame(decorationFrame);
      decorationFrame = null;
      view?.destroy();
      view = null;
    };
  });

  $effect(() => {
    if (!predictiveSuggestions) clearPredictions();
  });

  $effect(() => {
    void globalSymbols;
    void showExplicitSymbols;
    onlineAttempted.clear();
  });

  // Cambio di modalità/intensità/preferenze: rivaluta i paragrafi.
  $effect(() => {
    void mode;
    void intensity;
    void commercialOnly;
    void packId;
    void documentKey;
    void showExplicitSymbols;
    if (!view) return;
    analyzedSignature.clear();
    refinedSignature.clear();
    horizonSignatures.clear();
    refineSeq += 1;
    schedule(60);
  });

  // Simbolizzazione spenta o modalità solo testo: nasconde le decorazioni
  // senza perdere le associazioni già calcolate.
  $effect(() => {
    void autoEnabled;
    void mode;
    void showExplicitSymbols;
    if (!view) return;
    refreshDecorations();
  });

  // Il pittogramma selezionato cambia aspetto (bordo) senza ricostruire il DOM
  // del documento: basta una nuova passata di decorazioni.
  let previousSelectionKey = "";
  $effect(() => {
    const nextKey = selectedUnit ? `${selectedUnit.pid}:${selectedUnit.index}` : "";
    if (!view) return;
    if (nextKey === previousSelectionKey) return;
    previousSelectionKey = nextKey;
    refreshDecorations();
  });

  export function getDocJson(): unknown {
    return view ? view.state.doc.toJSON() : null;
  }

  export function setDocJson(json: unknown, plain?: string) {
    if (!view) return;
    clearPredictions();
    acceptedPrediction = null;
    horizonSignatures.clear();
    analyzeSeq++;
    let doc = null;
    try {
      doc = json ? schema.nodeFromJSON(json) : null;
    } catch {
      doc = null;
    }
    if (!doc) doc = schema.node("doc", null, [schema.node("paragraph", { pid: newPid() }, [])]);
    const state = ensurePids(
      EditorState.create({ doc, plugins: editorPlugins() })
    );
    view.updateState(state);
    analyzedSignature.clear();
    refinedSignature.clear();
    tokensByPid.clear();
    void plain;
    reportFormatting();
    schedule(40);
  }

  export function insertPlainText(text: string) {
    if (!view) return;
    const paragraphs = text
      .replace(/\r\n/g, "\n")
      .split(/\n{1,}/)
      .map((line) => line.trim())
      .filter((line, index, all) => line.length > 0 || all.length === 1)
      .map((line) =>
        schema.node(
          "paragraph",
          { pid: newPid() },
          line ? [schema.text(line)] : []
        )
      );
    const doc = schema.node("doc", null, paragraphs.length ? paragraphs : [schema.node("paragraph", { pid: newPid() }, [])]);
    view.updateState(EditorState.create({ doc, plugins: editorPlugins() }));
    analyzedSignature.clear();
    refinedSignature.clear();
    tokensByPid.clear();
    reportFormatting();
    schedule(40);
    view.focus();
  }

  export function getPlainText(): string {
    return collectParagraphs()
      .map((paragraph) => paragraph.text)
      .join("\n\n");
  }

  export function getParagraphs() {
    return collectParagraphs();
  }

  export function getTokens(): Map<string, CaaToken[]> {
    return new Map(tokensByPid);
  }

  export function refreshAll() {
    analyzedSignature.clear();
    refinedSignature.clear();
    refineSeq += 1;
    void cancelCurrentRefine();
    schedule(0);
  }

  /// Applica subito un pittogramma scelto nel pannello, senza aspettare la
  /// rianalisi: il foglio si aggiorna nello stesso istante in cui l'utente
  /// sceglie il suggerimento. Il testo non viene toccato.
  /// Token corrente per indice: serve a verificare che la scelta del pannello
  /// non venga applicata a una parola diversa dopo una rianalisi.
  /// Riallinea il paragrafo con i token già noti al chiamante. Serve quando
  /// una scelta manuale arriva mentre l'editor non ha ancora la mappa interna
  /// (per esempio subito dopo l'apertura di un documento).
  export function setTokensForPid(pid: string, tokens: CaaToken[]): void {
    if (!tokens.length) return;
    tokensByPid.set(pid, tokens);
    analyzedSignature.delete(pid);
    refreshDecorations();
    onAnalyzed(new Map(tokensByPid));
    scheduleHorizonRerank();
  }

  /// Sostituisce il testo dell'unità mantenendo il pittogramma corrente.
  /// Usato dal comando Ribbon «Cambia testo»: il simbolo resta bloccato,
  /// l'override di occorrenza viene salvato e la rianalisi è immediata.
  export async function changeTokenText(pid: string, index: number, value: string): Promise<boolean> {
    const text = value.trim();
    if (!view || !text) return false;
    const block = blockForPid(pid);
    const token = (tokensByPid.get(pid) ?? []).find((item) => item.index === index);
    if (!block || !token || !token.symbol_id) return false;
    const from = block.pos + 1 + token.start;
    const to = block.pos + 1 + token.end;
    if (from < 0 || to < from || to > view.state.doc.content.size) return false;
    const symbolId = token.symbol_id;
    const conceptId = token.concept_id;
    const hidden = token.hidden;
    const modifiers = token.modifiers ?? {
      plural: false,
      negation: false,
      past: false,
      future: false,
      manual: false,
    };
    view.dispatch(view.state.tr.insertText(text, from, to));
    // Mantiene il pittogramma e lo blocca: la rianalisi non deve sostituirlo.
    // La chiave stabile dipende dalla parola: cambiando il testo cambia, quindi
    // si salva la scelta sotto la chiave della parola nuova, altrimenti la
    // rianalisi non la troverebbe più.
    const tokens = tokensByPid.get(pid);
    const key = stableKeyFor(pid, tokens ?? [], index, text);
    await api
      .setDocumentOverride(documentKey, key, symbolId, conceptId ?? null, text)
      .catch(() => undefined);
    await api
      .setUnitState(documentKey, key, true, hidden, modifiers)
      .catch(() => undefined);
    if (tokens) {
      tokensByPid.set(
        pid,
        tokens.map((item) =>
          item.index === index
            ? { ...item, unit_key: key, surface: text, caption: text, locked: true }
            : item
        )
      );
    }
    analyzedSignature.delete(pid);
    refreshDecorations();
    onAnalyzed(new Map(tokensByPid));
    schedule(0);
    return true;
  }

  /// Inserisce le immagini scaricate on demand nei token che ne erano privi
  /// (tipicamente ARASAAC dopo la rimozione del catalogo locale). I valori
  /// `data:` sono PNG usati direttamente; gli altri restano SVG.
  export function hydrateSymbols(media: Record<string, string>): void {
    let changed = false;
    for (const [pid, tokens] of tokensByPid) {
      let touched = false;
      const next = tokens.map((token) => {
        const value = token.symbol_id ? media[token.symbol_id] : undefined;
        if (
          token.symbol_id &&
          !token.image &&
          value &&
          (token.pack_id === "arasaac" || !token.svg)
        ) {
          touched = true;
          return value.startsWith("data:")
            ? { ...token, image: value }
            : { ...token, svg: value };
        }
        return token;
      });
      if (touched) {
        tokensByPid.set(pid, next);
        analyzedSignature.delete(pid);
        changed = true;
      }
    }
    if (!changed) return;
    refreshDecorations();
    onAnalyzed(new Map(tokensByPid));
    if (selectedUnit) {
      const token = tokensByPid
        .get(selectedUnit.pid)
        ?.find((item) => item.index === selectedUnit.index);
      if (token) onSelectToken(selectedUnit.pid, token);
    }
  }

  export function tokenAt(pid: string, index: number): CaaToken | null {
    return tokensByPid.get(pid)?.find((token) => token.index === index) ?? null;
  }

  export function applyTokenSymbol(
    pid: string,
    index: number,
    alternative: {
      symbol_id: string;
      svg: string | null;
      image?: string | null;
      label: string;
      meaning: string;
      concept_id: string | null;
      approximate: boolean;
    }
  ): boolean {
    const tokens = tokensByPid.get(pid);
    if (!tokens) return false;
    const current = tokens.find((token) => token.index === index);
    if (!current) return false;
    const updated: CaaToken = {
      ...current,
      symbol_id: alternative.symbol_id,
      svg: alternative.svg,
      image: alternative.image ?? null,
      // La didascalia visibile resta la parola scritta; l'etichetta del
      // repertorio va nei metadati, non sotto il pittogramma.
      caption: current.surface,
      symbol_label: alternative.label,
      concept_id: alternative.concept_id,
      concept_label: alternative.label,
      meaning: alternative.meaning,
      strategy: "manual",
      approximate: alternative.approximate,
      locked: true,
    };
    tokensByPid.set(
      pid,
      tokens.map((token) => (token.index === index ? updated : token))
    );
    // La scelta manuale va salvata, altrimenti la rianalisi che segue la
    // digitazione la sostituisce con il risultato automatico. La chiave
    // stabile lega il pittogramma alla parola, non alla sua posizione.
    const key = current.unit_key ?? `${pid}:${index}`;
    if (!isTauri()) {
      webOverrides.set(key, {
        surface: current.surface,
        symbol_id: alternative.symbol_id,
        image: alternative.image ?? null,
        svg: alternative.svg ?? null,
        label: alternative.label,
      });
      saveWebOverrides();
    } else if (documentKey.trim()) {
      void api
        .setDocumentOverride(
          documentKey,
          key,
          alternative.symbol_id,
          alternative.concept_id,
          current.surface
        )
        .catch(() => undefined);
      void api
        .setUnitState(documentKey, key, true, updated.hidden, updated.modifiers)
        .catch(() => undefined);
    }
    // La firma non corrisponde più al risultato mostrato: la prossima analisi
    // deve rileggere il paragrafo dal motore.
    analyzedSignature.delete(pid);
    flashApplied(pid, index);
    // Ridisegno forzato: il chip appena scelto deve comparire subito, anche se
    // un'analisi in corso ha lasciato la chiave della striscia invariata.
    refreshDecorations();
    onAnalyzed(new Map(tokensByPid));
    onSelectToken(pid, updated);
    return true;
  }

  /// Applica lo stesso pittogramma a più unità in un solo aggiornamento:
  /// usato per l'ambito «tutte le occorrenze nel documento». Restituisce
  /// quante unità sono state aggiornate.
  export function applyTokenSymbols(
    entries: {
      pid: string;
      index: number;
      alternative: {
        symbol_id: string;
        svg: string | null;
        image?: string | null;
        label: string;
        meaning: string;
        concept_id: string | null;
        approximate: boolean;
      };
    }[]
  ): number {
    let count = 0;
    let selectedUpdate: { pid: string; token: CaaToken } | null = null;
    for (const entry of entries) {
      const tokens = tokensByPid.get(entry.pid);
      if (!tokens) continue;
      const current = tokens.find((token) => token.index === entry.index);
      if (!current) continue;
      const updated: CaaToken = {
        ...current,
        symbol_id: entry.alternative.symbol_id,
        svg: entry.alternative.svg,
        image: entry.alternative.image ?? null,
        caption: current.surface,
        symbol_label: entry.alternative.label,
        concept_id: entry.alternative.concept_id ?? current.concept_id,
        concept_label: entry.alternative.label,
        meaning: entry.alternative.meaning,
        strategy: "manual",
        approximate: entry.alternative.approximate,
        locked: true,
      };
      tokensByPid.set(
        entry.pid,
        tokens.map((token) => (token.index === entry.index ? updated : token))
      );
      const key = current.unit_key ?? `${entry.pid}:${entry.index}`;
      if (!isTauri()) {
        webOverrides.set(key, {
          surface: current.surface,
          symbol_id: entry.alternative.symbol_id,
          image: entry.alternative.image ?? null,
          svg: entry.alternative.svg ?? null,
          label: entry.alternative.label,
        });
        saveWebOverrides();
      } else if (documentKey.trim()) {
        void api
          .setDocumentOverride(
            documentKey,
            key,
            entry.alternative.symbol_id,
            entry.alternative.concept_id ?? current.concept_id,
            current.surface
          )
          .catch(() => undefined);
        void api
          .setUnitState(documentKey, key, true, updated.hidden, updated.modifiers)
          .catch(() => undefined);
      }
      analyzedSignature.delete(entry.pid);
      selectedUpdate = { pid: entry.pid, token: updated };
      count += 1;
    }
    if (count > 0) {
      if (selectedUpdate) flashApplied(selectedUpdate.pid, selectedUpdate.token.index);
      refreshDecorations();
      onAnalyzed(new Map(tokensByPid));
      if (selectedUpdate) onSelectToken(selectedUpdate.pid, selectedUpdate.token);
    }
    return count;
  }

  /// Applica un suggerimento automatico (Horizon) senza bloccare il token e
  /// senza salvarlo come override: al prossimo cambio di testo il motore
  /// riparte dalla parola nuova, invece di trascinare il pittogramma vecchio.
  export function applyAutomaticSymbols(
    entries: {
      pid: string;
      index: number;
      alternative: {
        symbol_id: string;
        svg: string | null;
        image?: string | null;
        pack_id?: string | null;
        label: string;
        meaning: string;
        concept_id: string | null;
        approximate: boolean;
      };
    }[],
    notify = true
  ): number {
    let count = 0;
    for (const entry of entries) {
      const tokens = tokensByPid.get(entry.pid);
      if (!tokens) continue;
      const current = tokens.find((token) => token.index === entry.index);
      if (!current || current.locked || current.hidden || current.strategy === "manual") continue;
      const updated: CaaToken = {
        ...current,
        symbol_id: entry.alternative.symbol_id,
        pack_id: entry.alternative.pack_id ?? current.pack_id,
        svg: entry.alternative.svg,
        image: entry.alternative.image ?? null,
        caption: current.surface,
        symbol_label: entry.alternative.label,
        concept_id: entry.alternative.concept_id ?? current.concept_id,
        concept_label: entry.alternative.label,
        meaning: entry.alternative.meaning,
        composition: [],
        strategy: "neural",
        approximate: true,
        locked: false,
      };
      tokensByPid.set(
        entry.pid,
        tokens.map((token) => (token.index === entry.index ? updated : token))
      );
      count += 1;
    }
    if (count > 0 && notify) {
      refreshDecorations();
      onAnalyzed(new Map(tokensByPid));
    }
    return count;
  }

  /// Aggiorna sul posto blocco, visibilità e modificatori dell'unità: il foglio
  /// cambia subito, senza attendere una rianalisi.
  export function applyTokenState(
    pid: string,
    index: number,
    patch: { locked?: boolean; hidden?: boolean; modifiers?: CaaToken["modifiers"] }
  ) {
    const tokens = tokensByPid.get(pid);
    if (!tokens) return;
    const current = tokens.find((token) => token.index === index);
    if (!current) return;
    const updated: CaaToken = {
      ...current,
      locked: patch.locked ?? current.locked,
      strategy: patch.locked === false && current.strategy === "manual" ? "exact" : current.strategy,
      hidden: patch.hidden ?? current.hidden,
      modifiers: patch.modifiers ?? current.modifiers,
    };
    tokensByPid.set(
      pid,
      tokens.map((token) => (token.index === index ? updated : token))
    );
    // Blocco, visibilità e modificatori devono sopravvivere alla rianalisi
    // anche in Tauri: senza scrittura nel database la rianalisi successiva
    // riportava l'unità allo stato automatico.
    const key = current.unit_key ?? `${pid}:${index}`;
    if (isTauri() && documentKey.trim()) {
      if (updated.locked) {
        // Bloccare deve fissare il pittogramma che si sta vedendo, non una
        // scelta precedente rimasta nella riga dopo lo sblocco: altrimenti una
        // seconda bloccatura riporterebbe il vecchio simbolo.
        void api
          .setDocumentOverride(
            documentKey,
            key,
            updated.symbol_id,
            updated.concept_id,
            updated.surface
          )
          .catch(() => undefined);
      }
      // Sbloccare aggiorna `locked` nella stessa riga: l'override del
      // simbolo resta scritto ma il motore lo ignora (legge solo le righe
      // bloccate), quindi l'unità torna al risultato automatico senza
      // perdere visibilità e modificatori.
      void api
        .setUnitState(documentKey, key, updated.locked, updated.hidden, updated.modifiers)
        .catch(() => undefined);
    }
    refreshDecorations();
    onAnalyzed(new Map(tokensByPid));
    onSelectToken(pid, updated);
  }

  export function refreshParagraph(pid: string) {
    analyzedSignature.delete(pid);
    refinedSignature.delete(pid);
    schedule(0);
  }

  function blockForPid(pid: string): { pos: number; node: PMNode } | null {
    if (!view) return null;
    let found: { pos: number; node: PMNode } | null = null;
    view.state.doc.descendants((node, pos) => {
      if (
        !found &&
        (node.type.name === "paragraph" || node.type.name === "heading") &&
        String(node.attrs.pid ?? "") === pid
      ) {
        found = { pos, node };
        return false;
      }
    });
    return found;
  }

  function mergeRange(
    list: { start: number; end: number }[],
    range: { start: number; end: number }
  ): { start: number; end: number }[] {
    const sorted = [...list, range].sort((a, b) => a.start - b.start);
    const out: { start: number; end: number }[] = [];
    for (const item of sorted) {
      const last = out[out.length - 1];
      if (last && item.start <= last.end + 1) {
        last.end = Math.max(last.end, item.end);
      } else {
        out.push({ ...item });
      }
    }
    return out;
  }

  function overlaps(
    a: { start: number; end: number },
    b: { start: number; end: number }
  ): boolean {
    return a.start < b.end && a.end > b.start;
  }

  function setBlockRanges(
    pid: string,
    merges: { start: number; end: number }[],
    splits: { start: number; end: number }[]
  ): boolean {
    const block = blockForPid(pid);
    if (!view || !block) return false;
    const tr = view.state.tr.setNodeMarkup(block.pos, null, {
      ...block.node.attrs,
      caa_merges: merges,
      caa_splits: splits,
    });
    view.dispatch(tr);
    analyzedSignature.delete(pid);
    refinedSignature.delete(pid);
    schedule(0);
    return true;
  }

  /// Unisce in una sola unità CAA le parole della selezione corrente (o
  /// dell'ultima selezione non vuota). L'operazione è una transazione
  /// ProseMirror: entra nella cronologia e viene salvata nel documento.
  export function mergeSelection(): boolean {
    if (!view) return false;
    const selection = view.state.selection;
    let from = selection.from;
    let to = selection.to;
    const resolved = view.state.doc.resolve(from);
    let depth = resolved.depth;
    while (
      depth > 0 &&
      resolved.node(depth).type.name !== "paragraph" &&
      resolved.node(depth).type.name !== "heading"
    ) {
      depth -= 1;
    }
    if (depth === 0) return false;
    const block = resolved.node(depth);
    const pid = String(block.attrs.pid ?? "");
    if (!pid) return false;
    const start = resolved.start(depth);
    let relFrom = from - start;
    let relTo = Math.min(to, resolved.end(depth)) - start;
    if (relFrom === relTo && lastBlockRange?.pid === pid) {
      relFrom = lastBlockRange.from;
      relTo = lastBlockRange.to;
    }
    if (relTo <= relFrom) return false;

    const tokens = (tokensByPid.get(pid) ?? []).filter(
      (token) => !token.is_punct && token.span > 0
    );
    const covered = tokens.filter((token) => token.end > relFrom && token.start < relTo);
    if (covered.length < 2) return false;
    const range = {
      start: Math.min(...covered.map((token) => token.start)),
      end: Math.max(...covered.map((token) => token.end)),
    };
    const paragraph = collectParagraphs().find((item) => item.pid === pid);
    if (!paragraph) return false;
    const merges = mergeRange(paragraph.merges, range);
    const splits = paragraph.splits.filter((item) => !overlaps(item, range));
    return setBlockRanges(pid, merges, splits);
  }

  /// Separa l'unità indicata: le parole tornano unità distinte e il motore
  /// non le rifonde automaticamente in questa occorrenza.
  export function splitUnit(pid: string, index: number): boolean {
    const token = (tokensByPid.get(pid) ?? []).find((item) => item.index === index);
    if (!token || token.span < 2) return false;
    const range = { start: token.start, end: token.end };
    const paragraph = collectParagraphs().find((item) => item.pid === pid);
    if (!paragraph) return false;
    const merges = paragraph.merges.filter((item) => !overlaps(item, range));
    const splits = mergeRange(paragraph.splits, range);
    return setBlockRanges(pid, merges, splits);
  }

  export function focus() {
    view?.focus();
  }

  /// Annulla l'ultima transazione dell'editor (usato dal pannello Assistente).
  export function undoEdit(): boolean {
    if (!view) return false;
    const done = undo(view.state, view.dispatch);
    if (done) view.focus();
    return done;
  }

  export function toggleBold() {
    if (!view) return;
    toggleMark(schema.marks.strong)(view.state, view.dispatch);
    view.focus();
  }

  export function toggleItalic() {
    if (!view) return;
    toggleMark(schema.marks.em)(view.state, view.dispatch);
    view.focus();
  }

  export function toggleUnderline() {
    if (!view) return;
    toggleMark(schema.marks.underline)(view.state, view.dispatch);
    view.focus();
  }

  export function toggleStrike() {
    if (!view) return;
    toggleMark(schema.marks.strike)(view.state, view.dispatch);
    view.focus();
  }

  export function toggleHighlight() {
    if (!view) return;
    toggleMark(schema.marks.highlight, { color: "#fff59d" })(view.state, view.dispatch);
    view.focus();
  }

  export function clearFormatting() {
    if (!view) return;
    const { from, to } = view.state.selection;
    view.dispatch(view.state.tr.removeMark(from, to));
    view.focus();
  }

  export function selectAllText() {
    if (!view) return;
    selectAll(view.state, view.dispatch);
    view.focus();
  }

  export function getSelectedText(): string {
    if (!view) return "";
    const { from, to } = view.state.selection;
    return view.state.doc.textBetween(from, to, "\n");
  }

  /// Testo dall'inizio del blocco al cursore, usato dalla lettura durante la
  /// digitazione. Non modifica il documento.
  export function textBeforeCursor(): string {
    if (!view) return "";
    const { from } = view.state.selection;
    const start = view.state.selection.$from.start();
    return view.state.doc.textBetween(start, from, " ");
  }

  export function currentBlockText(): string {
    if (!view) return "";
    return view.state.selection.$from.parent.textContent;
  }

  export function wordBeforeCursor(): string {
    const text = textBeforeCursor();
    const match = text.match(/[\p{L}\p{N}][\p{L}\p{N}'’\-]*\s*$/u);
    return match ? match[0].trim() : "";
  }

  /// Ultima frase già chiusa da punteggiatura prima del cursore. Da chiamare
  /// dopo che il carattere è stato inserito nel documento.
  export function sentenceBeforeCursor(): string {
    return completedSentenceBefore(textBeforeCursor());
  }

  /// Ultima frase del blocco corrente, utile su Invio prima che la divisione
  /// del paragrafo cambi il contenuto.
  export function currentSentenceText(): string {
    return lastSentence(currentBlockText());
  }

  export function deleteSelection() {
    if (!view || view.state.selection.empty) return;
    view.dispatch(view.state.tr.deleteSelection());
    view.focus();
  }

  /// Cancella il carattere prima del cursore: serve alla tastiera visuale,
  /// dove il tasto «Cancella» non può generare un backspace nativo.
  export function backspace() {
    if (!view) return;
    const { from, to } = view.state.selection;
    if (from !== to) {
      view.dispatch(view.state.tr.deleteSelection());
    } else if (from > 1) {
      view.dispatch(view.state.tr.delete(from - 1, from));
    }
    view.focus();
  }

  export function insertTextAtSelection(text: string) {
    if (!view || !text) return;
    view.dispatch(view.state.tr.insertText(text));
    view.focus();
  }

  /// Inserisce un'immagine inline nel punto del cursore. Il documento
  /// conserva i dati come `img` nel proprio JSON, quindi l'immagine resta
  /// anche dopo il salvataggio e la riapertura.
  export function insertImage(src: string, alt = "") {
    if (!view || !src) return;
    const node = schema.nodes.image.create({ src, alt });
    view.dispatch(view.state.tr.replaceSelectionWith(node, false));
    view.focus();
  }

  /// Nuovo paragrafo dalla tastiera visuale (il tasto Invio fisico funziona
  /// già, ma un pulsante touch non può generare una transazione ProseMirror).
  export function insertParagraph() {
    if (!view) return;
    splitBlockOrList(view.state, view.dispatch);
    view.focus();
  }

  export function insertPageBreak() {
    if (!view) return;
    const node = schema.nodes.paragraph.create({ pid: newPid(), page_break: true });
    view.dispatch(view.state.tr.replaceSelectionWith(node));
    view.focus();
  }

  export function applyParagraphAttr(patch: Record<string, unknown>) {
    if (!view) return;
    const { from, to } = view.state.selection;
    const tr = view.state.tr;
    view.state.doc.nodesBetween(from, to, (node, pos) => {
      if (node.type.name === "paragraph" || node.type.name === "heading") {
        tr.setNodeMarkup(pos, null, { ...node.attrs, ...patch });
      }
    });
    if (tr.docChanged) view.dispatch(tr);
    view.focus();
  }

  export function adjustFontSize(delta: number) {
    if (!view) return;
    const state = view.state;
    const marks = state.storedMarks ?? state.selection.$from.marks();
    const style = marks.find((mark) => mark.type.name === "text_style");
    const current = Number.parseFloat(style?.attrs.font_size ?? "15") || 15;
    const size = Math.min(48, Math.max(8, Math.round(current + delta)));
    const mark = schema.marks.text_style.create({
      color: style?.attrs.color ?? null,
      font_size: `${size}px`,
    });
    const { from, to, empty } = state.selection;
    const tr = state.tr;
    if (empty) {
      tr.addStoredMark(mark);
    } else {
      tr.removeMark(from, to, schema.marks.text_style).addMark(from, to, mark);
    }
    view.dispatch(tr);
    view.focus();
  }

  let copiedMarks: Mark[] = [];

  export function copyFormatting() {
    if (!view) return;
    const marks = view.state.storedMarks ?? view.state.selection.$from.marks();
    copiedMarks = marks.map((mark) => mark.type.create(mark.attrs));
  }

  export function applyCopiedFormatting() {
    if (!view || copiedMarks.length === 0) return;
    const { from, to, empty } = view.state.selection;
    const tr = view.state.tr;
    if (empty) {
      tr.setStoredMarks(copiedMarks.map((mark) => mark.type.create(mark.attrs)));
    } else {
      for (const mark of copiedMarks) {
        tr.addMark(from, to, mark.type.create(mark.attrs));
      }
    }
    view.dispatch(tr);
    view.focus();
  }

  function textMatches(query: string): { from: number; to: number }[] {
    if (!view || !query) return [];
    const matches: { from: number; to: number }[] = [];
    view.state.doc.descendants((node, pos) => {
      if (!node.isText || !node.text) return;
      let index = 0;
      while (index <= node.text.length) {
        const found = node.text.indexOf(query, index);
        if (found < 0) break;
        matches.push({ from: pos + found, to: pos + found + query.length });
        index = found + Math.max(1, query.length);
      }
    });
    return matches;
  }

  export function countMatches(query: string): number {
    return textMatches(query).length;
  }

  export function findNext(query: string, forward = true): boolean {
    if (!view || !query) return false;
    const matches = textMatches(query);
    if (matches.length === 0) return false;
    const anchor = view.state.selection.from;
    let match = forward
      ? matches.find((item) => item.from >= anchor)
      : [...matches].reverse().find((item) => item.to <= anchor);
    if (!match) match = forward ? matches[0] : matches[matches.length - 1];
    const tr = view.state.tr
      .setSelection(TextSelection.create(view.state.doc, match.from, match.to))
      .scrollIntoView();
    view.dispatch(tr);
    view.focus();
    return true;
  }

  export function replaceCurrent(query: string, replacement: string): boolean {
    if (!view || !query) return false;
    const { from, to } = view.state.selection;
    if (view.state.doc.textBetween(from, to) !== query) {
      if (!findNext(query)) return false;
    }
    if (view.state.doc.textBetween(view.state.selection.from, view.state.selection.to) !== query) {
      return false;
    }
    view.dispatch(view.state.tr.insertText(replacement));
    findNext(query);
    return true;
  }

  export function replaceAll(query: string, replacement: string): number {
    if (!view || !query) return 0;
    const matches = textMatches(query);
    if (matches.length === 0) return 0;
    const tr = view.state.tr;
    for (const match of [...matches].reverse()) {
      tr.insertText(replacement, match.from, match.to);
    }
    view.dispatch(tr);
    view.focus();
    return matches.length;
  }

  export function selectionInTable(): boolean {
    return view ? isInTable(view.state) : false;
  }

  export function tableAction(
    action: "addRowAfter" | "addColumnAfter" | "deleteRow" | "deleteColumn" | "mergeCells" | "splitCell"
  ): boolean {
    if (!view) return false;
    const commands = {
      addRowAfter,
      addColumnAfter,
      deleteRow,
      deleteColumn,
      mergeCells,
      splitCell,
    };
    const executed = commands[action](view.state, view.dispatch);
    if (executed) view.focus();
    return executed;
  }

  /// Applica colore/dimensione. Chiave assente = conserva il valore
  /// esistente; `null` esplicito = azzera. Con cursore senza selezione la
  /// formattazione resta come «stile di digitazione» (stored marks),
  /// come in LibreOffice: prima la funzione usciva subito e "talvolta
  /// non funzionava proprio".
  export function applyTextStyle(patch: { color?: string | null; font_size?: string | null }) {
    if (!view) return;
    const state = view.state;
    const { from, to, empty } = state.selection;
    const existing = (state.storedMarks ?? state.selection.$from.marks()).find(
      (mark) => mark.type.name === "text_style"
    );
    const mark = schema.marks.text_style.create({
      color: "color" in patch ? patch.color ?? null : (existing?.attrs.color ?? null),
      font_size:
        "font_size" in patch ? patch.font_size ?? null : (existing?.attrs.font_size ?? null),
    });
    const tr = state.tr;
    if (empty) {
      tr.addStoredMark(mark);
    } else {
      tr.removeMark(from, to, schema.marks.text_style).addMark(from, to, mark);
    }
    view.dispatch(tr);
    view.focus();
  }

  export function applyAlignment(align: string | null) {
    if (!view) return;
    const tr = view.state.tr;
    const { from, to } = view.state.selection;
    view.state.doc.nodesBetween(from, to, (node, pos) => {
      if (node.type.name === "paragraph" || node.type.name === "heading") {
        tr.setNodeMarkup(pos, null, { ...node.attrs, align });
      }
    });
    view.dispatch(tr);
    view.focus();
  }

  export function applyHeading(level: number | null) {
    if (!view) return;
    const type = level ? schema.nodes.heading : schema.nodes.paragraph;
    setBlockType(type, level ? { level } : {})(view.state, view.dispatch);
    view.focus();
  }

  export function toggleList(kind: "bullet" | "ordered") {
    if (!view) return;
    const type = kind === "bullet" ? schema.nodes.bullet_list : schema.nodes.ordered_list;
    wrapInList(type)(view.state, view.dispatch);
    view.focus();
  }

  export function insertTable(rows = 2, columns = 2) {
    if (!view) return;
    const cell = schema.nodes.table_cell;
    const row = schema.nodes.table_row;
    const tableType = schema.nodes.table;
    const rowNodes: import("prosemirror-model").Node[] = [];
    for (let r = 0; r < rows; r += 1) {
      const cells: import("prosemirror-model").Node[] = [];
      for (let c = 0; c < columns; c += 1) {
        cells.push(cell.createAndFill() as never);
      }
      rowNodes.push(row.create(null, cells));
    }
    const node = tableType.create(null, rowNodes);
    view.dispatch(view.state.tr.replaceSelectionWith(node));
    view.focus();
  }

  export function undoAction() {
    if (!view) return;
    undo(view.state, view.dispatch);
  }

  export function redoAction() {
    if (!view) return;
    redo(view.state, view.dispatch);
  }
</script>

<div class="editor-frame" bind:this={editorFrame}>
  <div class="editor" bind:this={host} data-mode={mode} data-border={borderStyle}></div>
  {#if predictions.length}
    <div
      class="prediction-bar"
      role="group"
      aria-label="Completamenti della parola"
      bind:this={predictionBar}
      style:left={`${predictionPosition.x}px`}
      style:top={`${predictionPosition.y}px`}
      onfocusin={() => (predictionInteraction = true)}
      onfocusout={(event) => {
        if (!predictionBar?.contains(event.relatedTarget as Node | null)) clearPredictions();
      }}
    >
      {#each predictions as item, index (item.word)}
        <button
          type="button"
          onpointerenter={() => (predictionInteraction = true)}
          onpointerdown={(event) => event.preventDefault()}
          onkeydown={(event) => {
            if (event.key === "Escape") {
              event.preventDefault();
              view?.focus();
              clearPredictions();
            }
          }}
          onclick={() => acceptPrediction(index)}
        >
          {#if autoEnabled && (item.symbol?.image || item.symbol?.svg)}
            <span class="prediction-symbol" aria-hidden="true">
              {#if item.symbol.image}<img src={item.symbol.image} alt="" />{:else}{@html item.symbol.svg ?? ""}{/if}
            </span>
          {/if}
          <strong>{item.word}</strong>
          <kbd>{shortcutLabel}+{index + 1}</kbd>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .editor-frame { position: relative; }
  .prediction-bar {
    position: absolute;
    z-index: 8;
    display: flex;
    flex-wrap: wrap;
    gap: .3rem;
    max-width: 100%;
    transform: translateY(calc(-100% - .25rem));
    padding: .25rem;
    border: 1px solid var(--border, #b9c5d5);
    border-radius: .75rem;
    background: color-mix(in srgb, var(--surface, #fff) 92%, transparent);
    box-shadow: 0 3px 12px #17233c20;
  }
  .prediction-bar button {
    display: inline-flex;
    align-items: center;
    gap: .35rem;
    min-height: 44px;
    padding: .25rem .5rem;
    border: 1px solid transparent;
    border-radius: .5rem;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }
  .prediction-bar button:hover { border-color: currentColor; }
  .prediction-bar button:focus-visible { outline: 2px solid currentColor; outline-offset: -2px; }
  .prediction-bar kbd { font-size: .75rem; }
  .prediction-symbol,
  .prediction-symbol :global(img),
  .prediction-symbol :global(svg) { width: 28px; height: 28px; object-fit: contain; }
</style>
