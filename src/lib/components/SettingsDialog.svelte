<script lang="ts">
  import { onMount } from "svelte";
  import { api, isTauri } from "../api";
  import { resetDecisionStatus } from "../decision/client";
  import { predictionModifiers } from "../editor/prediction";
  import type { PredictionModifier } from "../editor/prediction";
  import ModelManager from "./ModelManager.svelte";
  import { updateTypography, workspace } from "../workspace/layout";
  import { documentFontGroups, interfaceFontGroups } from "../workspace/fonts";
  import type {
    AiConfig,
    AiStatus,
    DecisionStatus,
    DecisionVerifyReport,
    OnlineProviderInfo,
    OnlineCustomProvider,
    AppInfo,
    DocumentSettings,
    LibraryStats,
    PackInfo,
    Preference,
    ToolOutcome,
    EditorMetrics,
    RuntimeDiagnostics,
    UpdateInfo,
  } from "../types";

  interface Props {
    settings: DocumentSettings;
    appInfo: AppInfo | null;
    stats: LibraryStats | null;
    packs: PackInfo[];
    aiStatus: AiStatus | null;
    preferences: Preference[];
    onUpdateSettings: (patch: Partial<DocumentSettings>) => void;
    onSetAiConfig: (config: AiConfig) => Promise<void>;
    onStatusChange: () => Promise<void>;
    onClearHistory: () => Promise<void>;
    onToast: (message: string, kind?: "info" | "warn" | "error") => void;
    onClose: () => void;
    editorMetrics: EditorMetrics;
    diagnostics: RuntimeDiagnostics | null;
    onRefreshDiagnostics: () => Promise<void>;
  }

  let {
    settings,
    appInfo,
    stats,
    packs,
    aiStatus,
    preferences,
    onUpdateSettings,
    onSetAiConfig,
    onStatusChange,
    onClearHistory,
    onToast,
    onClose,
    editorMetrics,
    diagnostics,
    onRefreshDiagnostics,
  }: Props = $props();

  let dialog = $state<HTMLDivElement | null>(null);
  let settingsBody: HTMLDivElement;
  const categories = [
    { id: "writing", label: "Scrittura e CAA" },
    { id: "appearance", label: "Aspetto e accessibilità" },
    { id: "libraries", label: "Librerie e repertori" },
    { id: "models", label: "Modelli e prestazioni" },
    { id: "system", label: "Preferenze e informazioni" },
  ] as const;
  let category = $state<(typeof categories)[number]["id"]>("writing");
  const typography = $derived($workspace.typography);
  let aiDraft = $state<AiConfig>({
    enabled: false,
    binary_path: "",
    model_path: "",
    threads: 1,
    context_size: 512,
    timeout_ms: 4000,
    backend: "auto",
    extra_args: [],
  });
  let toolChoice = $state("analyse_text_clarity");
  let toolInput = $state("");
  let toolOutcome = $state<ToolOutcome | null>(null);
  let toolBusy = $state(false);
  let diagnosticsBusy = $state(false);
  let onlineProviders = $state<OnlineProviderInfo[]>([]);
  let decisionStatus = $state<DecisionStatus | null>(null);
  let decisionVerify = $state<DecisionVerifyReport | null>(null);
  let decisionBusy = $state(false);
  let decisionError = $state("");
  let decisionConfirmRemove = $state(false);

  function decisionErrorText(err: unknown): string {
    return err instanceof Error ? err.message : String(err);
  }

  function notifyDecisionChanged() {
    resetDecisionStatus();
    if (typeof window !== "undefined") {
      window.dispatchEvent(new CustomEvent("caa-decision-changed"));
    }
  }

  async function refreshDecision() {
    if (!isTauri()) return;
    try {
      decisionStatus = await api.decisionStatus();
      decisionError = "";
    } catch (err) {
      decisionError = decisionErrorText(err);
    }
  }

  async function installDecision(force: boolean) {
    if (decisionBusy) return;
    decisionBusy = true;
    decisionError = "";
    try {
      await api.decisionModelInstall(force);
      notifyDecisionChanged();
      await refreshDecision();
      onToast("Modello Horizon installato e verificato.", "info");
    } catch (err) {
      decisionError = decisionErrorText(err);
      onToast(`Installazione non riuscita: ${decisionError}`, "error");
    } finally {
      decisionBusy = false;
    }
  }

  async function verifyDecision() {
    if (decisionBusy) return;
    decisionBusy = true;
    decisionError = "";
    try {
      decisionVerify = await api.decisionModelVerify();
      onToast(
        decisionVerify.ok ? "File del modello verificati." : "Verifica fallita: file mancanti o alterati.",
        decisionVerify.ok ? "info" : "error"
      );
    } catch (err) {
      decisionError = decisionErrorText(err);
    } finally {
      decisionBusy = false;
    }
  }

  async function removeDecision() {
    if (decisionBusy) return;
    decisionBusy = true;
    decisionError = "";
    try {
      await api.decisionModelRemove(true);
      decisionConfirmRemove = false;
      decisionVerify = null;
      notifyDecisionChanged();
      await refreshDecision();
      onToast("Modello Horizon rimosso. Le funzioni deterministiche restano attive.", "info");
    } catch (err) {
      decisionError = decisionErrorText(err);
    } finally {
      decisionBusy = false;
    }
  }
  let customProvider = $state<OnlineCustomProvider>({
    id: "",
    name: "",
    search_url: "",
    enabled: true,
    note: "",
  });
  let customProviderBusy = $state(false);

  const profiles = [
    {
      id: "risparmio",
      label: "Risparmio risorse",
      hint: "1 thread, contesto 512, analisi meno frequente. Per computer con 4 GB di RAM.",
      threads: 1,
      context: 512,
      timeout: 4000,
      analysis: 420,
      refine: 1200,
    },
    {
      id: "bilanciato",
      label: "Bilanciato",
      hint: "2 thread, contesto 1024: compromesso predefinito tra qualità e reattività.",
      threads: 2,
      context: 1024,
      timeout: 8000,
      analysis: 240,
      refine: 600,
    },
    {
      id: "elevate",
      label: "Prestazioni elevate",
      hint: "Più thread e contesto maggiore; la digitazione resta prioritaria.",
      threads: 2,
      context: 2048,
      timeout: 15000,
      analysis: 140,
      refine: 320,
    },
  ];

  function applyProfile(id: "risparmio" | "bilanciato" | "elevate" | "personalizzato") {
    if (id === "personalizzato") {
      onUpdateSettings({ perf_profile: id });
      return;
    }
    const profile = profiles.find((entry) => entry.id === id);
    if (!profile) return;
    const threads =
      id === "elevate"
        ? Math.min(8, Math.max(2, aiStatus?.hardware.cpu_cores ?? 4))
        : profile.threads;
    aiDraft = {
      ...aiDraft,
      threads,
      context_size: profile.context,
      timeout_ms: profile.timeout,
    };
    onUpdateSettings({
      perf_profile: id,
      analysis_debounce_ms: profile.analysis,
      refine_debounce_ms: profile.refine,
    });
    onToast(
      `Profilo «${profile.label}» applicato. Ricorda di salvare la configurazione IA.`,
      "info"
    );
  }

  async function refreshDiagnostics() {
    diagnosticsBusy = true;
    try {
      await onRefreshDiagnostics();
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    } finally {
      diagnosticsBusy = false;
    }
  }

  let updateInfo = $state<UpdateInfo | null>(null);
  let updateBusy = $state(false);

  /// Controllo esplicito: la fascia all'avvio può essere chiusa in fretta o
  /// non comparire se la rete era assente. Qui l'esito è sempre dichiarato.
  async function checkSoftwareUpdates() {
    if (updateBusy || !isTauri()) return;
    updateBusy = true;
    try {
      updateInfo = await api.checkUpdates();
      for (const warning of updateInfo.warnings) onToast(warning, "warn");
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    } finally {
      updateBusy = false;
    }
  }

  async function openReleases() {
    try {
      await api.openReleases();
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    }
  }

  const toolDefs = [
    { id: "analyse_text_clarity", label: "Chiarezza del testo", key: "text", hint: "Incolla un testo da analizzare" },
    { id: "simplify_sentence", label: "Semplifica una frase", key: "text", hint: "Scrivi la frase da semplificare" },
    { id: "generate_task_sequence", label: "Sequenza di passaggi", key: "task", hint: "Attività da scomporre, per esempio preparare lo zaino" },
    { id: "explain_application_feature", label: "Come si fa…", key: "question", hint: "Per esempio: come creo una tabella?" },
    { id: "prepare_svg_description", label: "Descrizione per un nuovo simbolo", key: "label", hint: "Etichetta del simbolo mancante" },
  ];
  const activeTool = $derived(toolDefs.find((entry) => entry.id === toolChoice) ?? toolDefs[0]);

  onMount(() => {
    dialog?.focus();
    if (isTauri()) {
      void refreshDecision();
      void api.listOnlineProviders().then((items) => (onlineProviders = items)).catch(() => {});
    }
    if (aiStatus) {
      aiDraft = {
        enabled: aiStatus.enabled,
        binary_path: aiStatus.binary_path,
        model_path: aiStatus.model_path,
        threads: aiStatus.threads,
        context_size: aiStatus.context_size,
        timeout_ms: aiStatus.timeout_ms,
        backend: aiStatus.backend,
        extra_args: [],
      };
    }
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    }
    if (event.key !== "Tab" || !dialog) return;
    const controls = Array.from(dialog.querySelectorAll<HTMLElement>(
      'button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), a[href], [tabindex="0"]'
    )).filter((control) => control.getClientRects().length > 0);
    const first = controls[0];
    const last = controls[controls.length - 1];
    if (event.shiftKey && (document.activeElement === first || document.activeElement === dialog)) {
      event.preventDefault();
      last?.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first?.focus();
    }
  }

  async function saveCustomProvider() {
    if (!isTauri()) return;
    customProviderBusy = true;
    try {
      onlineProviders = await api.saveOnlineProvider(customProvider);
      customProvider = { id: "", name: "", search_url: "", enabled: true, note: "" };
      onToast("Provider online aggiunto.", "info");
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    } finally {
      customProviderBusy = false;
    }
  }

  async function removeCustomProvider(id: string) {
    customProviderBusy = true;
    try {
      onlineProviders = await api.deleteOnlineProvider(id);
      onToast("Provider rimosso.", "info");
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    } finally {
      customProviderBusy = false;
    }
  }

  async function saveAi() {
    try {
      await onSetAiConfig(aiDraft);
      onToast("Configurazione IA salvata.", "info");
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    }
  }

  async function runTool() {
    const value = toolInput.trim();
    if (!value) {
      onToast("Scrivi il testo da elaborare.", "warn");
      return;
    }
    if (!isTauri()) {
      onToast("Gli strumenti IA richiedono l'app desktop.", "warn");
      return;
    }
    toolBusy = true;
    toolOutcome = null;
    try {
      toolOutcome = await api.aiRunTool(toolChoice, { [activeTool.key]: value });
    } catch (error) {
      onToast(error instanceof Error ? error.message : String(error), "error");
    } finally {
      toolBusy = false;
    }
  }
</script>

<div
  class="dialog-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onClose();
  }}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="settings-title"
    tabindex="-1"
    bind:this={dialog}
    onkeydown={onKeydown}
  >
    <header class="dialog__head">
      <h2 id="settings-title">Impostazioni</h2>
      <button class="btn btn--ghost" onclick={onClose} aria-label="Chiudi impostazioni">Chiudi ✕</button>
    </header>

    <nav class="settings-categories" aria-label="Categorie delle impostazioni">
      {#each categories as item}
        <button type="button" class:active={category === item.id} aria-pressed={category === item.id}
          onclick={() => { category = item.id; settingsBody.scrollTop = 0; }}>{item.label}</button>
      {/each}
    </nav>
    <div class="dialog__body" bind:this={settingsBody}>
      <section class="block" hidden={category !== "writing"}>
        <h3>Rappresentazione CAA</h3>
        <div class="row">
          <label for="dlg-intensity">Intensità</label>
          <select
            id="dlg-intensity"
            value={settings.intensity}
            onchange={(event) => onUpdateSettings({ intensity: (event.currentTarget as HTMLSelectElement).value as never })}
          >
            <option value="minima">Minima (parole chiave)</option>
            <option value="media">Intermedia</option>
            <option value="completa">Completa</option>
          </select>
        </div>
        <div class="row">
          <label for="dlg-auto">CAA automatica</label>
          <input
            id="dlg-auto"
            type="checkbox"
            checked={settings.auto_caa}
            onchange={(event) => onUpdateSettings({ auto_caa: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-neural">Reranking Horizon</label>
          <input
            id="dlg-neural"
            type="checkbox"
            disabled={!decisionStatus?.runtime_feature}
            checked={Boolean(decisionStatus?.runtime_feature && settings.neural_context)}
            onchange={(event) => onUpdateSettings({ neural_context: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <p class="hint">
          {#if decisionStatus?.runtime_feature}
          Il reranking Horizon usa il modello semantico installato e lavora
          durante la digitazione, offline. I token con scelta manuale o confidenza alta non
          vengono toccati.
          {:else}Horizon richiede una versione con ONNX. Restano attive le regole locali.{/if}
        </p>
        <div class="row">
          <label for="dlg-explicit">Mostra contenuti espliciti (adulti)</label>
          <input
            id="dlg-explicit"
            type="checkbox"
            checked={settings.show_explicit_symbols}
            onchange={(event) => onUpdateSettings({ show_explicit_symbols: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <p class="hint">
          Disattivato per impostazione predefinita. Esclude da ricerca, alternative, documenti ed
          esportazioni i termini sessuali o anatomici espliciti. Le scelte manuali non vengono
          cancellate; i contenuti espliciti vengono solo esclusi dalla vista e dalla stampa.
        </p>
        <div class="row">
          <label for="dlg-sym-articles">Simbolizza articoli (il, lo, la, un…)</label>
          <input
            id="dlg-sym-articles"
            type="checkbox"
            checked={settings.symbolize_articles}
            onchange={(event) => onUpdateSettings({ symbolize_articles: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-sym-preps">Simbolizza preposizioni (di, a, con…)</label>
          <input
            id="dlg-sym-preps"
            type="checkbox"
            checked={settings.symbolize_prepositions}
            onchange={(event) => onUpdateSettings({ symbolize_prepositions: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-sym-conj">Simbolizza congiunzioni (e, o, ma…)</label>
          <input
            id="dlg-sym-conj"
            type="checkbox"
            checked={settings.symbolize_conjunctions}
            onchange={(event) => onUpdateSettings({ symbolize_conjunctions: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-font">Carattere del documento</label>
          <select
            id="dlg-font"
            value={settings.font_family}
            onchange={(event) => onUpdateSettings({ font_family: (event.currentTarget as HTMLSelectElement).value })}
          >
            <option value="">Carattere del tema</option>
            {#each documentFontGroups as group (group.id)}
              <optgroup label={group.label}>
                {#each group.fonts as font (font.stack)}
                  {#if font.stack}
                    <option value={font.stack}>{font.label}</option>
                  {/if}
                {/each}
              </optgroup>
            {/each}
          </select>
        </div>
        <div class="row">
          <label for="dlg-border">Bordo del pittogramma</label>
          <select
            id="dlg-border"
            value={settings.border_style}
            onchange={(event) =>
              onUpdateSettings({ border_style: (event.currentTarget as HTMLSelectElement).value as never })}
          >
            <option value="nessuno">Nessun bordo</option>
            <option value="immagine">Bordo solo immagine</option>
            <option value="immagine_testo">Bordo immagine e testo</option>
            <option value="separato">Bordi separati</option>
            <option value="divisore">Bordo con divisore</option>
          </select>
        </div>
        <div class="row">
          <label for="dlg-mono">Stampa monocromatica</label>
          <input
            id="dlg-mono"
            type="checkbox"
            checked={settings.mono}
            onchange={(event) => onUpdateSettings({ mono: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
      </section>

      <section class="block" hidden={category !== "writing"}>
        <h3>Suggerimenti durante la scrittura</h3>
        <div class="row">
          <label for="dlg-predictive">Mostra i completamenti della parola</label>
          <input id="dlg-predictive" type="checkbox" checked={settings.predictive_suggestions}
            onchange={(event) => onUpdateSettings({ predictive_suggestions: event.currentTarget.checked })} />
        </div>
        <div class="row">
          <label for="dlg-prediction-shortcut">Combinazione per scegliere un suggerimento</label>
          <select id="dlg-prediction-shortcut" value={settings.prediction_modifier}
            disabled={!settings.predictive_suggestions}
            onchange={(event) => onUpdateSettings({ prediction_modifier: event.currentTarget.value as PredictionModifier })}>
            {#each predictionModifiers as modifier}
              <option value={modifier.id}>{modifier.label}+1 / 2 / 3</option>
            {/each}
          </select>
        </div>
        <p class="hint">Puoi scegliere uno dei tre suggerimenti anche con un clic o con Tab e Invio.</p>
      </section>
      <section class="block" hidden={category !== "appearance"}>
        <h3>Tipografia</h3>
        <p class="hint">
          La scala dell'interfaccia e quella del documento sono indipendenti dal testo già scritto:
          cambiano la resa, non il contenuto. I valori predefiniti si applicano ai nuovi documenti.
        </p>
        <div class="row">
          <label for="dlg-ui-scale">Scala dell'interfaccia ({typography.interfaceScale}%)</label>
          <input
            id="dlg-ui-scale"
            type="range"
            min="75"
            max="200"
            step="5"
            value={typography.interfaceScale}
            oninput={(event) =>
              updateTypography({ interfaceScale: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-ui-text">Testo dell'interfaccia (px)</label>
          <input
            id="dlg-ui-text"
            type="number"
            min="12"
            max="22"
            step="1"
            value={typography.interfaceTextSize}
            onchange={(event) =>
              updateTypography({ interfaceTextSize: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-ui-font">Carattere dell'interfaccia</label>
          <select
            id="dlg-ui-font"
            value={typography.interfaceFont}
            onchange={(event) =>
              updateTypography({ interfaceFont: (event.currentTarget as HTMLSelectElement).value })}
          >
            {#each interfaceFontGroups as group (group.id)}
              <optgroup label={group.label}>
                {#each group.fonts as font (font.stack)}
                  <option value={font.stack}>{font.label}</option>
                {/each}
              </optgroup>
            {/each}
          </select>
        </div>
        <div class="row">
          <label for="dlg-doc-scale">Scala del documento ({typography.documentScale}%)</label>
          <input
            id="dlg-doc-scale"
            type="range"
            min="75"
            max="200"
            step="5"
            value={typography.documentScale}
            oninput={(event) =>
              updateTypography({ documentScale: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-doc-font">Carattere predefinito dei documenti</label>
          <select
            id="dlg-doc-font"
            value={typography.defaultFontFamily}
            onchange={(event) =>
              updateTypography({
                defaultFontFamily: (event.currentTarget as HTMLSelectElement).value,
              })}
          >
            {#each documentFontGroups as group (group.id)}
              <optgroup label={group.label}>
                {#each group.fonts as font (font.stack)}
                  <option value={font.stack}>{font.label}</option>
                {/each}
              </optgroup>
            {/each}
          </select>
        </div>
        <div class="row">
          <label for="dlg-doc-size">Corpo predefinito (px)</label>
          <input
            id="dlg-doc-size"
            type="number"
            min="10"
            max="48"
            step="1"
            value={typography.defaultFontSize}
            onchange={(event) =>
              updateTypography({ defaultFontSize: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-doc-line">Interlinea predefinita</label>
          <input
            id="dlg-doc-line"
            type="number"
            min="1"
            max="2.5"
            step="0.05"
            value={typography.defaultLineHeight}
            onchange={(event) =>
              updateTypography({ defaultLineHeight: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-doc-spacing">Spazio dopo il paragrafo (px)</label>
          <input
            id="dlg-doc-spacing"
            type="number"
            min="0"
            max="40"
            step="1"
            value={typography.defaultParagraphSpacing}
            onchange={(event) =>
              updateTypography({ defaultParagraphSpacing: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-symbol-size">Dimensione dei pittogrammi (px)</label>
          <input
            id="dlg-symbol-size"
            type="number"
            min="24"
            max="140"
            step="2"
            value={typography.symbolSize}
            onchange={(event) =>
              updateTypography({ symbolSize: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label for="dlg-symbol-ratio">Rapporto pittogramma/testo ({typography.symbolTextRatio.toFixed(2)}×)</label>
          <input
            id="dlg-symbol-ratio"
            type="range"
            min="0.5"
            max="2"
            step="0.05"
            value={typography.symbolTextRatio}
            oninput={(event) =>
              updateTypography({ symbolTextRatio: Number(event.currentTarget.value) })}
          />
        </div>
        <div class="row">
          <label>Applica il carattere a questo documento</label>
          <button
            class="btn"
            type="button"
            onclick={() =>
              onUpdateSettings({
                font_family: typography.defaultFontFamily,
                font_size: typography.defaultFontSize,
              })}
          >Applica ora</button>
        </div>
        <p class="hint">
          I caratteri di alta leggibilità, scuola e pregrafismo sono distribuiti con licenza SIL
          OFL: se non sono installati nel sistema, l'app usa il ripiego della stessa categoria e il
          documento resta leggibile.
        </p>
      </section>

      <section class="block" hidden={category !== "appearance"}>
        <h3>Accessibilità</h3>
        <div class="row">
          <label for="dlg-theme">Tema</label>
          <select
            id="dlg-theme"
            value={settings.theme}
            onchange={(event) => onUpdateSettings({ theme: (event.currentTarget as HTMLSelectElement).value as never })}
          >
            <option value="chiaro">Chiaro</option>
            <option value="scuro">Scuro</option>
            <option value="contrasto">Alto contrasto</option>
            <option value="caa">Stile CAA (icone CAA, simboli grandi)</option>
            <option value="pastello">Pastello</option>
          </select>
        </div>
        <div class="row">
          <label>Interfaccia rapida</label>
          <div style="display:flex;gap:6px;flex-wrap:wrap">
            <button
              class="btn btn--solid"
              type="button"
              onclick={() =>
                onUpdateSettings({
                  theme: "caa",
                  symbol_layout: "parola",
                  border_style: "immagine_testo",
                  symbol_size: 64,
                  mode: "sopra",
                })}
            >Stile CAA</button>
            <button
              class="btn"
              type="button"
              onclick={() =>
                onUpdateSettings({
                  theme: "pastello",
                  symbol_layout: "parola",
                  border_style: "immagine_testo",
                  symbol_size: 60,
                  mode: "sopra",
                })}
            >Stile pastello</button>
          </div>
        </div>
        <div class="row">
          <label for="dlg-online">Ricerca online</label>
          <select
            id="dlg-online"
            value={settings.online_search}
            onchange={(event) => onUpdateSettings({ online_search: (event.currentTarget as HTMLSelectElement).value as never })}
          >
            <option value="off">Disattivata</option>
            <option value="suggest">Suggerisci automaticamente nel pannello</option>
            <option value="auto">Cerca automaticamente l'unità senza simbolo</option>
          </select>
        </div>
        <div class="row">
          <label for="dlg-online-auto">Inserisci i pittogrammi ARASAAC mentre scrivi</label>
          <input
            id="dlg-online-auto"
            type="checkbox"
            disabled={settings.online_search === "off"}
            checked={settings.online_auto_insert}
            onchange={(event) => onUpdateSettings({ online_auto_insert: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <p class="hint">
          Le parole minuscole senza simbolo vengono cercate su ARASAAC e salvate come copia
          offline; la frase completa non lascia il dispositivo. Nomi propri, numeri, email e URL
          sono esclusi. Disattiva questa opzione per usare solo il pannello.
        </p>
        <div class="row">
          <label for="dlg-animations">Animazioni</label>
          <select
            id="dlg-animations"
            value={settings.animations}
            onchange={(event) => onUpdateSettings({ animations: (event.currentTarget as HTMLSelectElement).value as never })}
          >
            <option value="full">Complete</option>
            <option value="reduced">Ridotte</option>
            <option value="off">Disattivate</option>
          </select>
        </div>
        <div class="row">
          <label for="dlg-typing-sound">Suoni di interfaccia</label>
          <input
            id="dlg-typing-sound"
            type="checkbox"
            checked={settings.typing_sound}
            onchange={(event) => onUpdateSettings({ typing_sound: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-speech-enabled">Sintesi vocale attiva</label>
          <input
            id="dlg-speech-enabled"
            type="checkbox"
            checked={settings.speech_enabled}
            onchange={(event) => onUpdateSettings({ speech_enabled: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <p class="hint">
          Disattivata per default: nessuna voce viene avviata finché non la abiliti.
          La lettura usa la voce neurale locale se disponibile, altrimenti la voce di sistema.
        </p>
        <div class="row">
          <label for="dlg-speak-words">Pronuncia la parola premendo spazio o Invio</label>
          <input
            id="dlg-speak-words"
            type="checkbox"
            disabled={!settings.speech_enabled}
            checked={settings.speak_words}
            onchange={(event) => onUpdateSettings({ speak_words: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        <div class="row">
          <label for="dlg-speak-sentences">Leggi la frase completata</label>
          <input
            id="dlg-speak-sentences"
            type="checkbox"
            disabled={!settings.speech_enabled}
            checked={settings.speak_sentences}
            onchange={(event) => onUpdateSettings({ speak_sentences: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
      </section>

      <section class="block" hidden={category !== "libraries"}>
        <h3>Librerie online</h3>
        <p class="hint">
          I repertori non sono più duplicati interamente in locale: ARASAAC, Global Symbols, Wikimedia e Openverse
          vengono interrogati via API pubblica e i risultati scelti vengono salvati come copia
          offline. Puoi aggiungere un provider pubblico che restituisca JSON con
          <code>results</code>, <code>image_url</code>, <code>title</code>, <code>license</code>.
        </p>
        <ul class="prefs">
          {#each onlineProviders as item (item.id)}
            <li>
              <strong>{item.name}</strong>
              <span class="hint"> · {item.enabled ? "attivo" : "disattivato"} · {item.id}</span>
              {#if !["arasaac", "wikimedia"].includes(item.id)}
                <button class="btn btn--ghost" disabled={customProviderBusy} onclick={() => void removeCustomProvider(item.id)}>Rimuovi</button>
              {/if}
            </li>
          {/each}
        </ul>
        <div class="row">
          <label for="dlg-online-id">ID</label>
          <input id="dlg-online-id" bind:value={customProvider.id} placeholder="mio-provider" style="width:120px" />
          <label for="dlg-online-name">Nome</label>
          <input id="dlg-online-name" bind:value={customProvider.name} placeholder="Repertorio personale" style="width:160px" />
        </div>
        <input bind:value={customProvider.search_url} placeholder={"https://api.example.org/search?q={query}"} aria-label="URL di ricerca del provider" style="width:100%" />
        <div class="row">
          <label><input type="checkbox" bind:checked={customProvider.enabled} /> Attivo</label>
          <button class="btn btn--solid" disabled={customProviderBusy} onclick={() => void saveCustomProvider()}>Aggiungi provider</button>
        </div>
      </section>

      <section class="block" hidden={category !== "libraries"}>
        <h3>Repertorio pittografico</h3>
        <div class="row">
          <label for="dlg-pack">Pacchetto</label>
          <select
            id="dlg-pack"
            value={settings.pack_id ?? ""}
            onchange={(event) => onUpdateSettings({ pack_id: (event.currentTarget as HTMLSelectElement).value || null })}
          >
            <option value="">Tutti i repertori</option>
            {#each packs as pack (pack.id)}
              <option value={pack.id}>{pack.name}</option>
            {/each}
          </select>
        </div>
        <div class="row">
          <label for="dlg-commercial">Solo simboli per uso commerciale</label>
          <input
            id="dlg-commercial"
            type="checkbox"
            checked={settings.commercial_only}
            onchange={(event) => onUpdateSettings({ commercial_only: (event.currentTarget as HTMLInputElement).checked })}
          />
        </div>
        {#if stats}
          <dl class="facts">
            <dt>Simboli</dt><dd>{stats.symbols}</dd>
            <dt>Concetti</dt><dd>{stats.concepts}</dd>
            <dt>Lemmi</dt><dd>{stats.lemmas}</dd>
            <dt>Espressioni</dt><dd>{stats.expressions}</dd>
          </dl>
        {/if}
        <p class="hint">
          Pittogrammi ARASAAC: autore Sergio Palao, titolare dei diritti ARASAAC — Governo di Aragona,
          licenza CC BY-NC-SA 4.0 (https://arasaac.org).
        </p>
        <button class="btn btn--ghost" onclick={() => void onClearHistory()}>
          Cancella cronologia ricerche
        </button>
      </section>

      <section class="block" hidden={category !== "models"}>
        <h3>Prestazioni</h3>
        <p class="hint">
          La digitazione ha sempre la priorità: l'analisi lessicale e quella neurale
          vengono pianificate dopo una pausa e possono essere annullate quando il testo cambia.
        </p>
        <div class="row" style="flex-wrap:wrap;gap:6px">
          {#each profiles as profile (profile.id)}
            <button
              class="btn"
              class:btn--solid={settings.perf_profile === profile.id}
              title={profile.hint}
              onclick={() => applyProfile(profile.id as "risparmio" | "bilanciato" | "elevate")}
            >{profile.label}</button>
          {/each}
          <button
            class="btn"
            class:btn--solid={settings.perf_profile === "personalizzato"}
            onclick={() => applyProfile("personalizzato")}
          >Personalizzato</button>
        </div>
        <p class="hint">
          {profiles.find((profile) => profile.id === settings.perf_profile)?.hint ??
            "Valori scelti manualmente: regola attesa dell'analisi e thread del modello."}
        </p>
        <div class="row">
          <label for="dlg-analysis-debounce">Attesa analisi (ms)</label>
          <input
            id="dlg-analysis-debounce"
            type="number"
            min="80"
            max="2000"
            step="20"
            value={settings.analysis_debounce_ms}
            onchange={(event) => onUpdateSettings({ perf_profile: "personalizzato", analysis_debounce_ms: Number((event.currentTarget as HTMLInputElement).value) || 240 })}
            style="width:90px"
          />
          <label for="dlg-refine-debounce">Attesa rifinitura IA (ms)</label>
          <input
            id="dlg-refine-debounce"
            type="number"
            min="200"
            max="5000"
            step="50"
            value={settings.refine_debounce_ms}
            onchange={(event) => onUpdateSettings({ perf_profile: "personalizzato", refine_debounce_ms: Number((event.currentTarget as HTMLInputElement).value) || 600 })}
            style="width:90px"
          />
        </div>
      </section>

      <section class="block" hidden={category !== "models"}>
        <h3>Intelligenza artificiale locale</h3>
        {#if aiStatus}
          <p class="hint">{aiStatus.note}</p>
          {#if aiStatus.last_error}
            <p class="warn">Ultimo errore: {aiStatus.last_error}</p>
          {/if}
        {/if}
        <div class="row">
          <label for="dlg-ai-enabled">Attiva modello locale</label>
          <input
            id="dlg-ai-enabled"
            type="checkbox"
            checked={aiDraft.enabled}
            onchange={(event) => (aiDraft.enabled = (event.currentTarget as HTMLInputElement).checked)}
          />
        </div>
        <label class="hint" for="dlg-ai-binary">Eseguibile llama.cpp</label>
        <input id="dlg-ai-binary" type="text" bind:value={aiDraft.binary_path} style="width:100%" />
        <label class="hint" for="dlg-ai-model">Modello GGUF</label>
        <input id="dlg-ai-model" type="text" bind:value={aiDraft.model_path} style="width:100%" />
        <div class="row">
          <label for="dlg-ai-threads">Thread</label>
          <input id="dlg-ai-threads" type="number" min="1" max="8" bind:value={aiDraft.threads} style="width:70px" />
          <label for="dlg-ai-ctx">Contesto</label>
          <input id="dlg-ai-ctx" type="number" min="512" max="8192" step="256" bind:value={aiDraft.context_size} style="width:90px" />
          <label for="dlg-ai-timeout">Timeout (ms)</label>
          <input id="dlg-ai-timeout" type="number" min="1000" max="60000" step="500" bind:value={aiDraft.timeout_ms} style="width:90px" />
        </div>
        <button class="btn btn--solid" onclick={() => void saveAi()}>Salva configurazione</button>
      </section>

      <section class="block" hidden={category !== "models"}>
        <h3>Motore decisionale semantico</h3>
        <p class="hint">
          Horizon multilingual-zeroshot-large · Apache-2.0 · 568M parametri · ONNX locale.
          Il modello sceglie fra alternative già calcolate e può applicare solo le scelte
          automatiche marcate come sicure; non genera contenuti e non esegue comandi.
        </p>
        {#if decisionStatus}
          <dl class="facts">
            <dt>Stato</dt>
            <dd>{decisionStatus.model.installed ? "installato" : "non installato"}</dd>
            <dt>Motore</dt>
            <dd>{decisionStatus.neural ? "Horizon (ONNX)" : "regole deterministiche"}</dd>
            <dt>Revisione</dt>
            <dd>{decisionStatus.model.revision.slice(0, 12)}</dd>
            <dt>Licenza</dt>
            <dd>{decisionStatus.model.license}</dd>
            <dt>Pesi</dt>
            <dd>{Math.round(decisionStatus.model.quantized_bytes / 1_048_576)} MB</dd>
            <dt>Cache</dt>
            <dd>{decisionStatus.cache.hits} hit · {decisionStatus.cache.misses} miss</dd>
          </dl>
          {#if decisionStatus.runtime_feature && !decisionStatus.model.installed}
            <p class="warn">
              Mancano {decisionStatus.model.missing.length} file. Le funzioni deterministiche
              restano attive; installa il modello per la classificazione semantica.
            </p>
          {/if}
          {#if !decisionStatus.runtime_feature}
            <p class="warn">
              ONNX non è disponibile. Su Android Horizon richiede un'app a 64 bit con
              il runtime integrato. Puoi verificare o rimuovere i file già presenti.
            </p>
          {/if}
        {:else}
          <p class="hint">Stato del motore non disponibile in anteprima browser.</p>
        {/if}
        {#if decisionError}
          <p class="warn">{decisionError}</p>
        {/if}
        {#if decisionVerify}
          <p class={decisionVerify.ok ? "hint" : "warn"}>
            Verifica: {decisionVerify.ok ? "tutti i file corrispondono" : "file mancanti o alterati"}.
          </p>
        {/if}
        <div class="row">
          <button
            class="btn btn--solid"
            disabled={decisionBusy || !isTauri() || !decisionStatus?.runtime_feature}
            onclick={() => void installDecision(Boolean(decisionStatus?.model.installed))}
          >{decisionStatus?.model.installed ? "Reinstalla modello" : "Installa modello"}</button>
          <button
            class="btn"
            disabled={decisionBusy || !isTauri() || !decisionStatus?.model.installed}
            onclick={() => void verifyDecision()}
          >Verifica integrità</button>
          {#if decisionStatus?.model.installed}
            {#if decisionConfirmRemove}
              <button class="btn" disabled={decisionBusy} onclick={() => (decisionConfirmRemove = false)}>Annulla</button>
              <button class="btn btn--solid" disabled={decisionBusy} onclick={() => void removeDecision()}>Conferma rimozione</button>
            {:else}
              <button class="btn" disabled={decisionBusy} onclick={() => (decisionConfirmRemove = true)}>Rimuovi modello</button>
            {/if}
          {/if}
        </div>
        <p class="hint">
          Dopo l'installazione il modello funziona senza connessione. La rimozione non tocca
          documenti, simboli o preferenze.
        </p>
      </section>

      <ModelManager {aiStatus} {onToast} {onStatusChange} />

      <section class="block" hidden={category !== "models"}>
        <h3>Diagnostica misurata</h3>
        <p class="hint">
          Valori letti dal sistema e dal WebView, non stimati. Apri questa sezione quando
          vuoi un controllo: la lettura non avviene durante la digitazione.
        </p>
        <div class="row">
          <button class="btn btn--solid" disabled={diagnosticsBusy} onclick={() => void refreshDiagnostics()}>
            {diagnosticsBusy ? "Misuro…" : "Aggiorna misure"}
          </button>
          <span class="hint">
            {diagnostics ? `Ultima lettura · ${diagnostics.platform}` : "Nessuna lettura ancora"}
          </span>
        </div>
        <dl class="facts">
          <dt>Latenza input p95</dt><dd>{editorMetrics.input_p95_ms} ms · peggiore {editorMetrics.input_worst_ms} ms</dd>
          <dt>Aggiornamento editor p95</dt><dd>{editorMetrics.update_p95_ms} ms</dd>
          <dt>Analisi eseguite</dt><dd>{editorMetrics.analysis_runs} · ultima {editorMetrics.last_analysis_ms} ms</dd>
          <dt>Blocchi &gt; 120 ms</dt><dd>{editorMetrics.long_tasks} · massimo {editorMetrics.longest_task_ms} ms</dd>
        </dl>
        {#if diagnostics}
          <dl class="facts">
            <dt>Memoria app</dt><dd>{diagnostics.app_process.resident_mb} MiB · CPU {diagnostics.app_process.cpu_percent}%</dd>
            <dt>Memoria modello</dt>
            <dd>
              {#if diagnostics.model_process}
                {diagnostics.model_process.resident_mb} MiB · PID {diagnostics.model_process.pid}
                {#if diagnostics.model_process.note}<span class="hint"> · {diagnostics.model_process.note}</span>{/if}
              {:else}
                modello non in esecuzione
              {/if}
            </dd>
            <dt>Modello attivo</dt><dd>{diagnostics.active_model}</dd>
            <dt>Coda neurale</dt><dd>{diagnostics.ai.pending}/{diagnostics.ai.queue_limit} · annullate {diagnostics.ai.cancelled}</dd>
            <dt>Inferenze</dt><dd>{diagnostics.ai.completed} completate · ultima {diagnostics.ai.last_ms} ms</dd>
            <dt>Simbolizzazione</dt><dd>{diagnostics.symbols.paragraphs} paragrafi · media {diagnostics.symbols.paragraphs > 0 ? Math.round(diagnostics.symbols.total_ms / diagnostics.symbols.paragraphs) : 0} ms · peggiore {diagnostics.symbols.worst_ms} ms</dd>
            <dt>Risultati obsoleti scartati</dt><dd>{diagnostics.symbols.stale_results}</dd>
            <dt>Voce attiva</dt><dd>{diagnostics.speech_active ? "sì" : "no"}</dd>
          </dl>
          <p class="hint">{diagnostics.app_process.note}</p>
        {:else}
          <p class="hint">
            Le misure di CPU e memoria richiedono l'app desktop: nella sola anteprima browser
            restano dichiarate come non disponibili.
          </p>
        {/if}
      </section>

      <section class="block" hidden={category !== "models"}>
        <h3>Strumenti IA</h3>
        <select bind:value={toolChoice} aria-label="Strumento IA">
          {#each toolDefs as definition (definition.id)}
            <option value={definition.id}>{definition.label}</option>
          {/each}
        </select>
        <textarea bind:value={toolInput} placeholder={activeTool.hint} aria-label="Testo per lo strumento IA"></textarea>
        <button class="btn btn--solid" disabled={toolBusy} onclick={() => void runTool()}>
          {toolBusy ? "Elaborazione…" : "Esegui"}
        </button>
        {#if toolOutcome}
          <p class="hint">Origine: {toolOutcome.source}</p>
          <pre>{JSON.stringify(toolOutcome.result, null, 2)}</pre>
          {#each toolOutcome.notes as note}
            <p class="hint">{note}</p>
          {/each}
        {/if}
      </section>

      <section class="block" hidden={category !== "system"}>
        <h3>Preferenze salvate</h3>
        {#if preferences.length === 0}
          <p class="hint">Nessuna preferenza. Le scelte fatte restano locali.</p>
        {:else}
          <ul class="prefs">
            {#each preferences as preference (preference.scope + preference.lemma + (preference.context_key ?? ""))}
              <li>
                «{preference.lemma}» → {preference.symbol_id}
                <span class="hint">({preference.scope}{preference.context_key ? ` · ${preference.context_key}` : ""})</span>
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      {#if appInfo}
        <section class="block" hidden={category !== "system"}>
          <h3>Informazioni</h3>
          <dl class="facts">
            <dt>Versione</dt><dd>{appInfo.version}</dd>
            <dt>Schema DB</dt><dd>v{appInfo.schema_version}</dd>
            <dt>Lessico</dt><dd>{appInfo.lexicon_lemmas} lemmi / {appInfo.lexicon_concepts} concetti</dd>
            <dt>Piattaforma</dt><dd>{appInfo.platform}</dd>
          </dl>
          <p class="hint">Dati locali: {appInfo.data_dir}</p>
          {#each appInfo.warnings as warning}
            <p class="warn">{warning}</p>
          {/each}
          {#if isTauri()}
            <div class="update-check">
              <div>
                <strong>Aggiornamenti dell'applicazione</strong>
                {#if updateInfo?.software_available && updateInfo.latest_version}
                  <p class="hint">
                    Versione {updateInfo.latest_version} disponibile. Aggiornamento automatico
                    sospeso: l'app non può ancora verificare la firma dell'installatore.
                  </p>
                {:else if updateInfo}
                  <p class="hint">
                    Nessuna versione più recente di {updateInfo.current_version}.
                  </p>
                {:else}
                  <p class="hint">Controlla se nel repository c'è una versione più recente.</p>
                {/if}
              </div>
              <div class="update-check__actions">
                <button
                  class="btn"
                  disabled={updateBusy}
                  onclick={() => void checkSoftwareUpdates()}
                >{updateBusy ? "Controllo…" : "Controlla aggiornamenti"}</button>
                {#if updateInfo?.software_available}
                  <button class="btn btn--solid" onclick={() => void openReleases()}>
                    Vedi versione su GitHub
                  </button>
                {/if}
              </div>
            </div>
          {/if}
        </section>
      {/if}
    </div>
  </div>
</div>

<style>
  .dialog-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    z-index: 80;
  }
  .dialog {
    background: var(--surface, #fff);
    color: inherit;
    width: min(760px, 100%);
    max-height: 86vh;
    border-radius: 14px;
    box-shadow: 0 24px 60px rgba(15, 23, 42, 0.35);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .dialog__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 18px;
    border-bottom: 1px solid rgba(100, 116, 139, 0.25);
  }
  .dialog__head h2 {
    margin: 0;
    font-size: 1.05rem;
  }
  .dialog__body {
    overflow: auto;
    padding: 12px 18px 20px;
    background: color-mix(in srgb, var(--surface, #fff) 94%, currentColor);
  }
  .settings-categories {
    display: flex;
    flex-wrap: wrap;
    gap: .35rem;
    padding: .55rem 1rem;
    border-bottom: 1px solid var(--border, #b9c5d5);
  }
  .settings-categories button {
    border: 1px solid transparent;
    border-radius: .6rem;
    padding: .4rem .7rem;
    min-height: 44px;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .settings-categories button.active {
    border-color: currentColor;
    font-weight: 700;
    background: color-mix(in srgb, var(--surface, #fff) 91%, currentColor);
  }
  .settings-categories button:focus-visible { outline: 2px solid currentColor; outline-offset: 2px; }
  .block {
    padding: .9rem 1rem;
    margin-bottom: .65rem;
    border: 1px solid var(--border, #d6deea);
    border-radius: .8rem;
    background: var(--surface, #fff);
  }
  .block h3 {
    margin: 0 0 8px;
    font-size: 0.9rem;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 0;
    flex-wrap: wrap;
  }
  .row label {
    font-size: 0.85rem;
  }
  .hint {
    font-size: 0.78rem;
    opacity: 0.75;
    margin: 4px 0;
  }
  .warn {
    font-size: 0.8rem;
    color: #b45309;
    margin: 4px 0;
  }
  .update-check {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 12px;
    padding: 12px;
    border: 1px solid var(--border, rgba(100, 116, 139, 0.35));
    border-radius: var(--radius, 10px);
    background: var(--surface-alt, rgba(148, 163, 184, 0.08));
  }
  .update-check__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 2px 12px;
    margin: 8px 0;
    font-size: 0.82rem;
  }
  .facts dt {
    font-weight: 600;
  }
  .facts dd {
    margin: 0;
  }
  .prefs {
    margin: 8px 0;
    padding-left: 18px;
    font-size: 0.82rem;
  }
  textarea {
    width: 100%;
    min-height: 64px;
    margin-top: 6px;
  }
  pre {
    white-space: pre-wrap;
    font-size: 0.76rem;
    background: rgba(100, 116, 139, 0.12);
    padding: 8px;
    border-radius: 8px;
  }
</style>
