<script lang="ts">
  import { onMount, tick } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api } from "../api";
  import { classify } from "../decision/client";
  import { isNeuralMethod } from "../decision/ranking";
  import MaterialSheet from "./MaterialSheet.svelte";
  import { loadRecent } from "../recent";
  import PackageManager from "./PackageManager.svelte";
  import type { CatalogItem, CatalogOverview, CatalogPage } from "../types";

  interface Props {
    onOpen: (id: string, sourceType: string, readOnly: boolean) => void;
    onClose: () => void;
    profileId?: string;
    canEdit?: boolean;
    onCopy?: (path: string) => void;
    developerMode?: boolean;
    onOpenDeveloperLibrary?: () => void;
  }

  let { onOpen, onClose, profileId = "local", canEdit = true, onCopy, developerMode = false, onOpenDeveloperLibrary }: Props = $props();

  const FAVORITES_KEY = "caa.library.favorites.v2";
  const RECENTS_KEY = "caa.library.recents.v2";

  type Stored = { id: string; title: string; source_type: string; at: number };

  function readStored(key: string): Stored[] {
    try {
      const raw = localStorage.getItem(key);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      return Array.isArray(parsed)
        ? parsed.filter((item) => item && typeof item.id === "string")
        : [];
    } catch {
      return [];
    }
  }

  function writeStored(key: string, value: Stored[]) {
    try {
      localStorage.setItem(key, JSON.stringify(value.slice(0, 40)));
    } catch {
      /* lo spazio locale può essere pieno: la libreria resta usabile */
    }
  }

  let sheet = $state.raw<CatalogItem[]>([]);
  let compare = $state.raw<CatalogItem[]>([]);
  let installed = $state.raw<import("../types").LibraryPackageState[]>([]);
  let printable = $state(false);
  let support = $state("");
  let filters = $state(false);
  let personalTab = $state("all");
  let message = $state("");
  let requestNo = 0;
  let anchor = "";
  const copies = $derived(canEdit ? loadRecent().filter(r => r.librarySource && r.profileId === profileId) : []);
  function selectCompare(item: CatalogItem) {
    compare = compare.some(i => i.id === item.id)
      ? compare.filter(i => i.id !== item.id) : [...compare,item].slice(0,2);
  }

  function show(items: CatalogItem[], id = items[0].id) {
    if (!sheet.length) anchor = visible.some(i => i.id === id) ? id : visible.find(i => items.some(item => item.id === i.id))?.id ?? id;
    sheet = items;
  }

  async function backToCards(id: string) {
    sheet = [];
    await tick();
    const card = document.getElementById("sheet-" + id);
    if (card) card.focus({preventScroll:true});
    else document.getElementById("library-query")?.focus({preventScroll:true});
  }

  function keep(id: string) {
    try {
      sessionStorage.setItem("caa.library.return." + profileId, JSON.stringify({
        query,category,subcategory,audience,interactiveOnly,symbolsOnly,printable,support,
        sort,compact,offset,personalTab,id,index:visible.findIndex(i=>i.id===id),y:window.scrollY
      }));
    } catch { /* La consultazione resta disponibile senza memoria di sessione. */ }
  }

  async function resume() {
    let saved;
    try {
      const key = "caa.library.return." + profileId;
      saved = JSON.parse(sessionStorage.getItem(key) || "null");
      sessionStorage.removeItem(key);
    } catch { saved = null; }
    if (!saved || typeof saved.id !== "string" || typeof saved.query !== "string") {
      await runSearch(true);
      return;
    }
    ({query, category, subcategory, audience, interactiveOnly, symbolsOnly, printable,
      support, sort, compact, offset, personalTab} = saved);
    await runSearch(false);
    if (category !== "personali" && page && !page.items.length && offset > 0) {
      offset = Math.max(0,Math.floor((page.total-1)/24)*24);
      await runSearch(false);
    }
    await tick();
    if (category === "copie") {
      document.getElementById("my-copies")?.focus();
      return;
    }
    const target = visible.find(item=>item.id===saved.id);
    const nearest = target ?? visible[Math.max(0,Math.min(saved.index,visible.length-1))];
    if (!target) message = "Il materiale non è più tra i risultati.";
    window.scrollTo(0,saved.y);
    await backToCards(nearest?.id ?? "");
    const active = document.activeElement;
    if (active instanceof HTMLElement && (active.getBoundingClientRect().top < 80 || active.getBoundingClientRect().bottom > innerHeight))
      active.scrollIntoView({block:"center"});
  }

  function resetFilters() {
    audience = "tutte"; interactiveOnly = symbolsOnly = printable = false;
    support = subcategory = ""; applyFilter();
  }

  let favorites = $state<Stored[]>([]);
  let recents = $state<Stored[]>([]);
  let overview = $state<CatalogOverview | null>(null);
  let page = $state<CatalogPage | null>(null);
  let personal = $state<CatalogItem[]>([]);
  let category = $state("tutti");
  let subcategory = $state("");
  let query = $state("");
  let audience = $state("tutte");
  let interactiveOnly = $state(false);
  let symbolsOnly = $state(false);
  let sort = $state("rilevanza");
  let compact = $state(false);
  let loading = $state(true);
  let error = $state("");
  let offset = $state(0);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let packagesOpen = $state(false);
  let devReloadTimer: ReturnType<typeof setTimeout> | null = null;
  let unlistenDevChanges: (() => void) | null = null;
  let catalogSuggestions = $state<Record<string, { id: string; label: string }>>({});
  let catalogBusyId = $state<string | null>(null);
  let objectiveSuggestions = $state<Record<string, string>>({});
  let objectiveBusyId = $state<string | null>(null);
  let exerciseSuggestions = $state<Record<string, string>>({});
  let exerciseBusyId = $state<string | null>(null);

  const visible = $derived(category === "personali" ? personal : page?.items ?? []);
  const groups = $derived.by(() => {
    const families = new Map<string,CatalogItem[]>();
    for (const item of visible) {
      const key = item.activity?.family_id;
      if (key) families.set(key,[...(families.get(key) ?? []),item]);
    }
    return [...families.values()].filter(items => items.length > 1);
  });

  const selectedCategory = $derived(
    overview?.categories.find((item) => item.id === category) ?? null
  );
  const favoriteIds = $derived(new Set(favorites.map((item) => item.id)));
  const personalCount = $derived(
    new Set([...favorites.map((item) => item.id), ...recents.map((item) => item.id)]).size
  );

  // Aggiornamenti della libreria: il conteggio è per pacchetto, così il
  // pulsante «Pacchetti» dice subito quante categorie hanno una versione
  // più recente invece di lasciare l'utente a cercarla.
  let libraryUpdates = $state(0);
  let libraryDir = $state("");
  let packageBusy = $state(false);
  let packageMessage = $state("");

  async function refreshPackageUpdates() {
    try {
      const status = await api.libraryPackagesStatus(false);
      installed = status.packages;
      libraryUpdates = status.outdated;
      libraryDir = status.library_dir;
    } catch {
      libraryUpdates = 0;
    }
  }

  async function applyPackageUpdates() {
    packageBusy = true;
    packageMessage = "";
    try {
      const report = await api.libraryPackagesUpdateAll("inclusa", true);
      packageMessage =
        report.updated === 0 && !report.failed
          ? "Nessun pacchetto da aggiornare."
          : `${report.updated} pacchetti aggiornati${report.failed ? `, ${report.failed} non riusciti` : ""}.`;
      if (report.warnings.length) packageMessage += " " + report.warnings.join(" ");
      await refreshPackageUpdates();
      overview = await api.libraryCatalog();
      await runSearch(true);
    } catch (err) {
      packageMessage = err instanceof Error ? err.message : String(err);
    } finally {
      packageBusy = false;
    }
  }

  onMount(() => {
    void refreshPackageUpdates();
  });

  onMount(() => {
    favorites = readStored(FAVORITES_KEY);
    recents = readStored(RECENTS_KEY);
    void (async () => {
      try {
        overview = await api.libraryCatalog();
      } catch (err) {
        error = err instanceof Error ? err.message : String(err);
      }
      await resume();
    })();
    return () => { requestNo++; if (timer) clearTimeout(timer); };
  });

  /// In modalità sviluppatore il bridge avvisa quando un coding agent cambia
  /// la libreria: il browser per categorie si aggiorna senza riavviare l'app.
  onMount(() => {
    if (!developerMode) return;
    void listen("developer-library-changed", () => {
      if (devReloadTimer) clearTimeout(devReloadTimer);
      devReloadTimer = setTimeout(() => {
        void reloadAfterPackages();
      }, 250);
    })
      .then((unlisten) => {
        unlistenDevChanges = unlisten;
      })
      .catch(() => {
        /* anteprima browser: nessun evento Tauri */
      });
    return () => {
      if (devReloadTimer) clearTimeout(devReloadTimer);
      if (unlistenDevChanges) unlistenDevChanges();
    };
  });

  /// Dopo aver attivato o sospeso un pacchetto i conteggi e i risultati
  /// devono riflettere subito la scelta, senza riavviare l'app.
  async function reloadAfterPackages() {
    try {
      overview = await api.libraryCatalog();
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    }
    if (category === "personali") await loadPersonal();
    else await runSearch(true);
  }

  async function runSearch(reset = true) {
    if (timer) clearTimeout(timer);
    if (category === "copie") { requestNo++; loading = false; error = ""; return; }
    if (category === "personali") {
      await loadPersonal();
      return;
    }
    const request = ++requestNo;
    loading = true;
    error = "";
    const nextOffset = reset ? 0 : offset;
    try {
      const result = await api.librarySearch({
        query: query.trim() || undefined,
        category: category === "tutti" ? undefined : category,
        subcategory: subcategory || undefined,
        audience: audience === "tutte" ? undefined : audience,
        interactive: interactiveOnly ? true : undefined,
        needs_symbols: symbolsOnly ? true : undefined,
        printable: printable || undefined, support: support || undefined,
        sort,
        offset: nextOffset,
        limit: 24,
      });
      if (request !== requestNo) return;
      page = result;
      offset = nextOffset;
    } catch (err) {
      if (request !== requestNo) return;
      error = err instanceof Error ? err.message : String(err);
      page = null;
    } finally {
      if (request === requestNo) loading = false;
    }
  }

  async function loadPersonal() {
    const request = ++requestNo;
    loading = true;
    error = "";
    const ids = [
      ...new Set((personalTab === "fav" ? favorites : personalTab === "recent" ? recents : [...favorites,...recents]).map(item => item.id)),
    ];
    try {
      const result = ids.length ? await api.libraryByIds(ids) : [];
      if (request !== requestNo) return;
      const needle = query.trim().toLocaleLowerCase();
      personal = result.filter(i => (!printable || i.classification.printable)
        && (!interactiveOnly || i.classification.interactive) && (!symbolsOnly || i.classification.needs_symbols)
        && (!support || i.activity?.support === support)
        && (audience === "tutte" || i.classification.audience === audience)
        && [i.title,i.description,i.classification.objective].join(" ").toLocaleLowerCase().includes(needle));
    } catch (err) {
      if (request !== requestNo) return;
      error = err instanceof Error ? err.message : String(err);
      personal = [];
    } finally {
      if (request === requestNo) loading = false;
    }
  }

  function selectCategory(id: string) {
    filters = false; message = "";
    if (timer) clearTimeout(timer);
    category = id;
    subcategory = "";
    offset = 0;
    if (id === "personali") {
      void loadPersonal();
    } else {
      void runSearch(true);
    }
  }

  function selectSubcategory(id: string) {
    subcategory = subcategory === id ? "" : id;
    offset = 0;
    void runSearch(true);
  }

  function onQueryInput() {
    requestNo++;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => void runSearch(true), 260);
  }

  function applyFilter() {
    offset = 0;
    void runSearch(true);
  }

  function changePage(delta: number) {
    if (!page) return;
    const next = Math.max(0, Math.min(page.total - 1, page.offset + delta * page.limit));
    if (next === page.offset) return;
    offset = next;
    void runSearch(false).then(() => document.getElementById("result-heading")?.focus());
  }

  function remember(item: { id: string; title: string; source_type: string }, key: "fav" | "recent") {
    const entry: Stored = {
      id: item.id,
      title: item.title,
      source_type: item.source_type,
      at: Date.now(),
    };
    if (key === "fav") {
      const exists = favorites.some((value) => value.id === item.id);
      favorites = exists
        ? favorites.filter((value) => value.id !== item.id)
        : [entry, ...favorites];
      writeStored(FAVORITES_KEY, favorites);
      if (category === "personali") void loadPersonal();
    } else {
      recents = [entry, ...recents.filter((value) => value.id !== item.id)];
      writeStored(RECENTS_KEY, recents);
    }
  }

  async function suggestCatalogCategory(item: CatalogItem) {
    if (catalogBusyId) return;
    const categories = (overview?.categories ?? []).filter((entry) => entry.id !== "personali");
    if (categories.length < 2) return;
    catalogBusyId = item.id;
    try {
      const response = await classify({
        task: "content_cataloguing",
        input: {
          text: `${item.title}. ${item.description}. ${item.classification.objective}`,
        },
        candidates: categories.map((entry) => ({ id: entry.id, label: entry.name })),
        options: { mode: "suggest", multi_label: false },
      });
      if (
        response &&
        response.status === "completed" &&
        isNeuralMethod(response.metadata.method) &&
        response.selected_candidate_id
      ) {
        const top = response.ranked_candidates[0];
        catalogSuggestions = {
          ...catalogSuggestions,
          [item.id]: {
            id: response.selected_candidate_id,
            label: top?.label ?? response.selected_candidate_id,
          },
        };
      }
    } finally {
      catalogBusyId = null;
    }
  }

  async function suggestObjective(item: CatalogItem) {
    if (objectiveBusyId) return;
    objectiveBusyId = item.id;
    try {
      const response = await classify({
        task: "learning_objective",
        input: {
          text: `${item.title}. ${item.description}. ${item.classification.objective}`,
        },
        options: { mode: "suggest" },
      });
      if (
        response &&
        response.status === "completed" &&
        isNeuralMethod(response.metadata.method) &&
        response.selected_candidate_id
      ) {
        const top = response.ranked_candidates[0];
        objectiveSuggestions = {
          ...objectiveSuggestions,
          [item.id]: top?.label ?? response.selected_candidate_id,
        };
      }
    } finally {
      objectiveBusyId = null;
    }
  }

  async function suggestExercise(item: CatalogItem) {
    if (exerciseBusyId) return;
    exerciseBusyId = item.id;
    try {
      const response = await classify({
        task: "exercise_type",
        input: {
          text: `${item.title}. ${item.description}. ${item.classification.objective}`,
        },
        options: { mode: "suggest" },
      });
      if (
        response &&
        response.status === "completed" &&
        isNeuralMethod(response.metadata.method) &&
        response.selected_candidate_id
      ) {
        const top = response.ranked_candidates[0];
        exerciseSuggestions = {
          ...exerciseSuggestions,
          [item.id]: top?.label ?? response.selected_candidate_id,
        };
      }
    } finally {
      exerciseBusyId = null;
    }
  }

  function open(item: CatalogItem, readOnly: boolean) {
    keep(anchor && sheet.length ? anchor : item.id);
    remember(item, "recent");
    onOpen(item.id, item.source_type, readOnly);
  }

  function categoryName(id: string): string {
    return overview?.categories.find((item) => item.id === id)?.name ?? id;
  }
</script>

<div class="library">
  <header class="library__top">
    <div class="library__brand">
      <button class="btn btn--ghost" onclick={onClose} aria-label="Torna alla schermata iniziale">‹ Home</button>
      <div>
        <h1>Libreria dei materiali</h1>
        <p>Disponibile sul dispositivo</p>
      </div>
    </div>
    <div class="library__search">
      <label class="sr-only" for="library-query">Cerca nella libreria</label>
      <input
        id="library-query"
        type="search"
        placeholder="Cerca un’attività, per esempio preparare lo zaino"
        bind:value={query}
        oninput={onQueryInput}
        onkeydown={e => { if (e.key === "Enter") applyFilter(); }}
      />
      {#if query}
        <button class="btn btn--ghost" onclick={() => { query = ""; applyFilter(); }} aria-label="Cancella ricerca">×</button>
      {/if}
    </div>
    <button class="btn narrow" aria-controls="catalog-filters" aria-expanded={filters} onclick={() => filters = !filters}>Categorie e filtri</button>
    <button
      class="btn"
      aria-pressed={compact}
      onclick={() => (compact = !compact)}
      title="Passa dalla griglia visiva all'elenco compatto"
    >{compact ? "Griglia" : "Elenco"}</button>
    {#if developerMode && onOpenDeveloperLibrary}
      <button class="btn btn--dev" onclick={onOpenDeveloperLibrary} title="Solo versione di sviluppo">
        Libreria DEV
      </button>
    {/if}
    <button
      class="btn btn--solid"
      aria-label={libraryUpdates > 0
        ? `Gestisci i pacchetti: ${libraryUpdates} aggiornamenti disponibili`
        : "Gestisci i pacchetti della libreria"}
      onclick={() => (packagesOpen = true)}
    >Pacchetti{libraryUpdates > 0 ? ` (${libraryUpdates})` : ""}</button>
  </header>

  {#if libraryUpdates > 0}
    <div class="library__update" role="status">
      <span>
        <strong>{libraryUpdates}</strong>
        {libraryUpdates === 1 ? "pacchetto ha" : "pacchetti hanno"} una versione più recente.
        {#if libraryDir}<span class="library__dir">Cartella: {libraryDir}</span>{/if}
      </span>
      <button class="btn btn--solid" disabled={packageBusy} onclick={() => void applyPackageUpdates()}>
        {packageBusy ? "Aggiornamento…" : "Aggiorna ora"}
      </button>
      <button class="btn" onclick={() => (packagesOpen = true)}>Scegli pacchetto</button>
    </div>
  {/if}
  {#if packageMessage}
    <p class="library__notice" role="status" aria-live="polite">{packageMessage}</p>
  {/if}

  <div class="library__body">
    <aside id="catalog-filters" class="library__side" class:expanded={filters} aria-label="Categorie">
      <button
        class="side-item"
        class:side-item--active={category === "tutti"}
        onclick={() => selectCategory("tutti")}
      >
        <span>Tutti i materiali</span>
        <span class="side-count">{overview?.total ?? "…"}</span>
      </button>
      {#if overview}
        {#each overview.categories as item (item.id)}
          {#if item.id !== "personali"}
            <button
              class="side-item"
              class:side-item--active={category === item.id}
              onclick={() => selectCategory(item.id)}
            >
              <span>{item.name}</span>
              <span class="side-count">{item.count}</span>
            </button>
            {#if category === item.id && item.subcategories.length}
              <div class="subcategories">
                {#each item.subcategories as sub (sub.id)}
                  {#if sub.count > 0}
                    <button
                      class="sub-item"
                      class:sub-item--active={subcategory === sub.id}
                      title={sub.description}
                      onclick={() => selectSubcategory(sub.id)}
                    >{sub.name} <span>{sub.count}</span></button>
                  {/if}
                {/each}
              </div>
            {/if}
          {/if}
        {/each}
        <button
          class="side-item"
          class:side-item--active={category === "personali"}
          onclick={() => {personalTab="all";selectCategory("personali");}}
        >
          <span>Documenti personali</span>
          <span class="side-count">{personalCount}</span>
        </button>
      {/if}
      <div class="library__filters">
        <h2>Filtri</h2>
        <label>Tipo di supporto
          <select bind:value={support} onchange={applyFilter}>
            <option value="">Tutti i supporti</option>
            {#each ["checklist","sequenza verticale","sequenza lineare","striscia orizzontale"] as mode}
              <option value={mode}>{mode}</option>
            {/each}
          </select>
        </label>
        <button class="btn" onclick={resetFilters}>Azzera filtri</button>
        <label>Pubblico
          <select bind:value={audience} onchange={applyFilter}>
            <option value="tutte">Tutti</option>
            <option value="infanzia">Infanzia</option>
            <option value="primaria">Primaria</option>
            <option value="secondaria">Secondaria</option>
            <option value="adulti">Adulti</option>
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={interactiveOnly} onchange={applyFilter} /> Solo interattivi</label>
        <label class="check"><input type="checkbox" bind:checked={symbolsOnly} onchange={applyFilter} /> Usa pittogrammi</label>
        <label>Ordina
          <select bind:value={sort} onchange={applyFilter}>
            <option value="rilevanza">Rilevanza</option>
            <option value="nome">Nome</option>
            <option value="pagine">Numero di pagine</option>
            <option value="complessita">Complessità</option>
          </select>
        </label>
      </div>
    </aside>

    <main class="library__main">
      <div class="quick">
        <button class="btn" aria-pressed={category !== "personali" && category !== "copie"} onclick={() => selectCategory("tutti")}>Materiali</button>
        {#if canEdit && onCopy}
          <button id="my-copies" class="btn" aria-pressed={category === "copie"} onclick={() => selectCategory("copie")}>Le mie copie</button>
        {/if}
        <button class="btn" aria-pressed={category === "personali" && personalTab === "fav"} onclick={() => {personalTab="fav";selectCategory("personali");}}>Preferiti</button>
        <button class="btn" aria-pressed={category === "personali" && personalTab === "recent"} onclick={() => {personalTab="recent";selectCategory("personali");}}>Recenti</button>
        {#if category !== "copie"}
          <button class="btn print" aria-pressed={printable} onclick={() => {printable=!printable;applyFilter();}}>{printable ? "✓ Stampabile" : "Stampabile"}</button>
        {/if}
      </div>
      {#if message}<p role="status">{message}</p>{/if}
      {#if compare.length}
        <div class="tray">
          <span>{compare.map(i=>i.title).join(" · ")}</span>
          <button class="btn btn--solid" disabled={compare.length !== 2} onclick={() => show(compare)}>Confronta ({compare.length}/2)</button>
          <button class="btn" onclick={() => compare=[]}>Svuota</button>
        </div>
      {/if}
      <nav class="breadcrumb" aria-label="Percorso">
        <button onclick={() => selectCategory("tutti")}>Libreria</button>
        {#if category !== "tutti"}
          <span aria-hidden="true">›</span>
          <button onclick={() => selectCategory(category)}>{category === "personali" ? "Documenti personali" : category === "copie" ? "Le mie copie" : categoryName(category)}</button>
        {/if}
        {#if subcategory}
          <span aria-hidden="true">›</span>
          <span>{selectedCategory?.subcategories.find((sub) => sub.id === subcategory)?.name ?? subcategory}</span>
        {/if}
      </nav>

      <div class="library__heading">
        <div>
          <h2 id="result-heading" tabindex="-1">
            {#if category === "copie"}
              Le mie copie
            {:else if category === "personali"}
              {personalTab === "fav" ? "Preferiti" : personalTab === "recent" ? "Recenti" : "Documenti personali"}
            {:else if selectedCategory}
              {selectedCategory.name}
            {:else}
              Tutti i materiali
            {/if}
          </h2>
          <p>
            {#if category === "personali"}
              Materiali salvati o aperti su questo dispositivo.
            {:else if category === "copie"}
              Copie della libreria presenti nei documenti recenti di questo profilo.
            {:else if selectedCategory}
              {selectedCategory.description}
            {:else}
              Scegli una categoria o cerca per obiettivo e competenza.
            {/if}
          </p>
        </div>
        <span class="result-count">
          {#if category === "personali"}{personal.length}{:else if category === "copie"}{copies.length}{:else if page}{page.total}{:else}…{/if} materiali
        </span>
      </div>

      {#if error}
        <p class="notice notice--error" role="alert">{error}</p>
      {:else if loading}
        <p class="notice">Caricamento della libreria…</p>
      {:else if category === "copie"}
        {#each copies.filter(c=>c.title.toLowerCase().includes(query.toLowerCase())) as copy}
          <div class="tray"><strong>{copy.title}</strong><button class="btn" onclick={() => {keep("");onCopy?.(copy.path);}}>Apri la mia copia</button></div>
        {:else}
          <p class="notice">Nessuna copia recente corrisponde alla ricerca.</p>
        {/each}
      {:else if category === "personali"}
        {#if personal.length === 0}
          <div class="empty">
            <h3>Nessun documento personale</h3>
            <p>Apri un modello e premi la stella per ritrovarlo qui. I documenti aperti di recente compaiono automaticamente.</p>
          </div>
        {:else}
          <div class="cards" class:cards--compact={compact}>
            {#each personal as item (item.id)}
              {@render materialCard(item)}
            {/each}
          </div>
        {/if}
      {:else if overview && overview.categories.filter((item) => item.id !== "personali").length === 0}
        <div class="empty">
          <h3>Libreria materiali non installata</h3>
          <p>
            Questa installazione è snella: i modelli e le tabelle della libreria non sono inclusi
            nel pacchetto. L'app funziona normalmente; apri Pacchetti per scaricare i repertori o
            consultare la pagina della release.
          </p>
          <button class="btn btn--solid" onclick={() => (packagesOpen = true)}>Apri Pacchetti</button>
        </div>
      {:else if page && page.items.length === 0}
        <div class="empty">
          <h3>Nessun risultato</h3>
          <p>Prova con un sinonimo, togli un filtro o scegli un'altra categoria.</p>
          {#if printable}<button class="btn" onclick={() => {printable=false;applyFilter();}}>Rimuovi Stampabile</button>{/if}
          <button class="btn" onclick={resetFilters}>Azzera i filtri</button>
        </div>
      {:else if page}
        {#if groups.length && query.trim()}
          {@const group = groups[0]}
          <div class="tray">
            <div><strong>{group[0].activity?.label}</strong><br/>{group.length} varianti in questa pagina</div>
            <button class="btn btn--solid" onclick={() => show(group.slice(0,2))}>Confronta le prime due</button>
          </div>
        {/if}
        <div class="cards" class:cards--compact={compact}>
          {#each page.items as item (item.id)}
            {@render materialCard(item)}
          {/each}
        </div>
        {#if page.total > page.limit}
          <div class="pager">
            <button class="btn" disabled={page.offset === 0} onclick={() => changePage(-1)}>‹ Precedenti</button>
            <span>{page.offset + 1}–{Math.min(page.offset + page.limit, page.total)} di {page.total}</span>
            <button class="btn" disabled={page.offset + page.limit >= page.total} onclick={() => changePage(1)}>Successivi ›</button>
          </div>
        {/if}
      {/if}
    </main>
  </div>
</div>

{#if sheet.length}
  {#key sheet}
    <MaterialSheet items={sheet} {installed} {canEdit}
      onClose={() => void backToCards(anchor)} onUse={open}
      onCompare={items => show(items)} onPick={item => show([item])}
      onCategory={id => {sheet=[];query="";support="";audience="tutte";printable=interactiveOnly=symbolsOnly=false;selectCategory(id);}} />
  {/key}
{/if}
{#if packagesOpen}
  <PackageManager
    onClose={() => {
      packagesOpen = false;
      void refreshPackageUpdates();
    }}
    onChanged={() => void reloadAfterPackages()}
  />
{/if}

{#snippet materialCard(item: CatalogItem)}
  <article class="card" class:card--compact={compact}>
    <div class="preview">
      {#if item.preview_svg}
        <img loading="lazy" alt="" src={"data:image/svg+xml;charset=utf-8," + encodeURIComponent(item.preview_svg)} />
      {:else}
        <span class="preview__missing">Anteprima non disponibile</span>
      {/if}
    </div>
    <div class="card__body">
      <div class="card__kicker">
        <span>{item.activity?.support || item.classification.subcategory}</span>
        {#if item.activity?.editorial}<span class="badge">Bozza DEV</span>{/if}
        {#if item.classification.printable}<span class="badge">Stampabile</span>{/if}
        {#if item.featured}<span class="badge badge--accent">Consigliato</span>{/if}
        {#if item.classification.interactive}<span class="badge">Interattivo</span>{/if}
      </div>
      <h3>{item.title}</h3>
      <p class="card__desc">{item.classification.objective || item.description}</p>
      {#if item.activity?.paths.length}<p class="card__objective">{item.activity.paths.join(" · ")}</p>{/if}
      <div class="card__meta">
        <span>{item.pages} {item.pages === 1 ? "pagina" : "pagine"}</span>
        <span>{item.classification.audience}</span>
        <span>{item.classification.complexity}</span>
        {#if item.classification.needs_symbols}<span>pittogrammi</span>{/if}
        {#if item.missing_symbols}<span class="badge badge--warn">{item.missing_symbols} simboli mancanti</span>{/if}
      </div>
      {#if catalogSuggestions[item.id]}
        <p class="hint">
          Categoria suggerita: <strong>{catalogSuggestions[item.id].label}</strong>
          <button class="btn" onclick={() => selectCategory(catalogSuggestions[item.id].id)}>Filtra</button>
        </p>
      {/if}
      {#if objectiveSuggestions[item.id]}
        <p class="hint">
          Obiettivo suggerito: <strong>{objectiveSuggestions[item.id]}</strong>
        </p>
      {/if}
      {#if exerciseSuggestions[item.id]}
        <p class="hint">
          Esercizio suggerito: <strong>{exerciseSuggestions[item.id]}</strong>
        </p>
      {/if}
      <div class="card__actions">
        {#if copies.some(copy => copy.librarySource === item.id) && onCopy}
          <button class="btn" onclick={() => {
            const copy = copies.find(c => c.librarySource === item.id);
            if (copy) { keep(item.id); onCopy?.(copy.path); }
          }}>Apri la mia copia</button>
        {/if}
        <button id={"sheet-"+item.id} class="btn btn--solid" onclick={() => show([item])}>Apri scheda</button>
        <button class="btn" onclick={() => open(item, true)}>Usa</button>
        <button class="star" aria-pressed={favoriteIds.has(item.id)} aria-label={(favoriteIds.has(item.id) ? "Rimuovi dai preferiti " : "Aggiungi ai preferiti ")+item.title} onclick={() => remember(item,"fav")}>{favoriteIds.has(item.id) ? "★" : "☆"}</button>
      </div>
      <div class="card__actions">
        <label><input type="checkbox" checked={compare.some(i=>i.id===item.id)} disabled={compare.length === 2 && !compare.some(i=>i.id===item.id)} onchange={() => selectCompare(item)} /> Confronta</label>
        <details><summary>Strumenti</summary>
        <button
          class="btn"
          onclick={() => void suggestCatalogCategory(item)}
          disabled={catalogBusyId === item.id}
        >{catalogBusyId === item.id ? "…" : "Classifica"}</button>
        <button
          class="btn"
          onclick={() => void suggestObjective(item)}
          disabled={objectiveBusyId === item.id}
        >{objectiveBusyId === item.id ? "…" : "Obiettivo"}</button>
        <button
          class="btn"
          onclick={() => void suggestExercise(item)}
          disabled={exerciseBusyId === item.id}
        >{exerciseBusyId === item.id ? "…" : "Esercizio"}</button>
        </details>
      </div>
    </div>
  </article>
{/snippet}

<style>
  .library {
    min-height: calc(100vh - var(--explicit-warning-height, 0px));
    display: flex;
    flex-direction: column;
    background: var(--bg, #f6f8fb);
    color: #0f172a;
  }
  .library__top {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    padding: 14px clamp(14px, 3vw, 32px);
    background: #fff;
    border-bottom: 1px solid #dbe3ee;
    position: sticky;
    top: 0;
    z-index: 5;
  }
  .library__brand { display: flex; gap: 12px; align-items: center; }
  .library__brand h1 { margin: 0; font-size: 19px; }
  .library__brand p { margin: 2px 0 0; color: #64748b; font-size: 12px; }
  .library__search { flex: 1 1 320px; display: flex; gap: 6px; max-width: 620px; }
  .library__search input {
    flex: 1;
    min-width: 160px;
    padding: 9px 12px;
    border: 1px solid #cbd5e1;
    border-radius: 10px;
    font: inherit;
    background: #f8fafc;
  }
  .library__body { flex: 1; display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 0; }
  .library__side {
    padding: 16px 12px 24px;
    border-right: 1px solid #dbe3ee;
    background: #fff;
    max-height: calc(100vh - 74px - var(--explicit-warning-height, 0px));
    overflow: auto;
  }
  .side-item, .sub-item {
    width: 100%;
    display: flex;
    justify-content: space-between;
    gap: 8px;
    border: 0;
    background: transparent;
    padding: 8px 9px;
    border-radius: 8px;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    color: #1e293b;
  }
  .side-item:hover, .sub-item:hover { background: #f1f5f9; }
  .side-item--active { background: #0f766e; color: #fff; font-weight: 700; }
  .side-count { opacity: 0.72; font-size: 11px; }
  .subcategories { padding: 2px 0 8px 10px; border-left: 2px solid #e2e8f0; margin-left: 8px; }
  .sub-item { font-size: 12px; padding: 5px 7px; color: #475569; }
  .sub-item--active { background: #ccfbf1; color: #115e59; font-weight: 700; }
  .library__filters { margin-top: 18px; padding-top: 14px; border-top: 1px solid #e2e8f0; display: grid; gap: 8px; }
  .library__filters h2 { margin: 0 0 2px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #64748b; }
  .library__filters label { display: grid; gap: 4px; font-size: 12px; color: #475569; }
  .library__filters select { padding: 6px 8px; border: 1px solid #cbd5e1; border-radius: 8px; font: inherit; background: #fff; }
  .library__filters .check { display: flex; gap: 7px; align-items: center; }
  .library__main { padding: 18px clamp(14px, 3vw, 32px) 30px; min-width: 0; }
  .breadcrumb { display: flex; gap: 6px; align-items: center; font-size: 12px; color: #64748b; flex-wrap: wrap; }
  .breadcrumb button { border: 0; background: none; color: #0f766e; font: inherit; cursor: pointer; padding: 0; }
  .library__update {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin: 0 0 10px;
    padding: 10px 12px;
    border: 1px solid var(--warn, #a15c00);
    border-left-width: 4px;
    border-radius: var(--radius, 12px);
    background: var(--warn-soft, #fff3d6);
    color: var(--ink, #17202a);
    font-size: 13px;
  }
  .library__update > span:first-child { display: flex; flex-wrap: wrap; gap: 8px; align-items: baseline; }
  .library__dir { color: var(--muted, #4b5763); font-size: 11.5px; }
  .library__notice {
    margin: 0 0 10px;
    padding: 8px 12px;
    border-radius: var(--radius, 12px);
    background: var(--surface-2, #eef2f8);
    color: var(--ink, #17202a);
    font-size: 12.5px;
  }
  .library__heading { display: flex; justify-content: space-between; gap: 16px; align-items: flex-start; margin: 8px 0 14px; }
  .library__heading h2 { margin: 0; font-size: 24px; }
  .library__heading p { margin: 4px 0 0; color: #64748b; font-size: 13px; max-width: 760px; }
  .result-count { white-space: nowrap; font-size: 12px; color: #64748b; padding-top: 6px; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 16px; }
  .cards--compact { grid-template-columns: 1fr; gap: 8px; }
  .card {
    background: #fff;
    border: 1px solid #dbe3ee;
    border-radius: 14px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    transition: box-shadow 140ms ease, transform 140ms ease;
  }
  .card:hover { box-shadow: 0 8px 24px #0f172a1a; transform: translateY(-1px); }
  .card--compact { flex-direction: row; }
  .card--compact .preview { width: 180px; min-width: 180px; height: auto; }
  .preview {
    aspect-ratio: 4 / 3;
    background: #eef2f7;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    border-bottom: 1px solid #e2e8f0;
  }
  .preview img { width: 100%; height: 100%; display: block; object-fit:contain; }
  .preview__missing { color: #64748b; font-size: 12px; }
  .card__body { padding: 12px 14px 14px; display: flex; flex-direction: column; gap: 6px; flex: 1; }
  .card__kicker { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; font-size: 11px; color: #0f766e; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; }
  .badge { display: inline-flex; align-items: center; border-radius: 999px; background: #e2e8f0; color: #334155; padding: 2px 7px; font-size: 10px; font-weight: 700; letter-spacing: 0; text-transform: none; }
  .badge--accent { background: #ccfbf1; color: #115e59; }
  .badge--warn { background: #fef3c7; color: #92400e; }
  .card h3 { margin: 0; font-size: 16px; line-height: 1.25; }
  .card__desc { margin: 0; font-size: 12.5px; color: #475569; line-height: 1.4; }
  .card__objective { margin: 0; font-size: 11.5px; color: #0f766e; }
  .card__meta { display: flex; flex-wrap: wrap; gap: 6px; font-size: 11px; color: #64748b; margin-top: auto; }
  .card__meta > span:not(.badge)::after { content: "·"; margin-left: 6px; color: #cbd5e1; }
  .card__meta > span:last-child::after { content: ""; }
  .card__actions { display: flex; gap: 6px; align-items: center; margin-top: 4px; }
  .star { margin-left: auto; border: 0; background: none; font-size: 22px; cursor: pointer; color: #f59e0b; padding: 0 4px; }
  .pager { display: flex; justify-content: center; align-items: center; gap: 12px; margin-top: 22px; font-size: 12px; color: #64748b; }
  .notice { padding: 14px; border-radius: 10px; background: #fff; border: 1px solid #dbe3ee; color: #475569; }
  .notice--error { border-color: #fecaca; background: #fef2f2; color: #991b1b; }
  .empty { background: #fff; border: 1px dashed #cbd5e1; border-radius: 14px; padding: 34px; text-align: center; color: #475569; }
  .empty h3 { margin: 0 0 6px; color: #0f172a; }
  .empty p { margin: 0 0 14px; }
  .btn {
    border: 1px solid #cbd5e1;
    background: #fff;
    color: #1e293b;
    border-radius: 10px;
    min-height: 36px;
    padding: 7px 11px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .btn:focus-visible { outline: 3px solid var(--accent, #1f5bd8); outline-offset: 2px; }
  .library__update .btn { min-height: var(--touch-target, 44px); }
  .btn:hover { background: #f1f5f9; }
  .btn--solid { background: #0f766e; border-color: #0f766e; color: #fff; font-weight: 700; }
  .btn--solid:hover { background: #115e59; }
  .btn--ghost { border-color: transparent; background: transparent; }
  .btn--dev { border-color: #0f766e; color: #0f766e; font-weight: 700; }
  .btn:disabled { opacity: 0.45; cursor: not-allowed; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  .narrow {display:none}
  .quick,.tray { display:flex; align-items:center; flex-wrap:wrap; gap:8px; margin-bottom:16px; }
  .quick .btn[aria-pressed=true] { color:#fff; background:#12635e; border-color:#12635e; }
  .print {margin-left:auto}
  .tray {border-radius:14px;background:#def1ee;color:#114844;padding:14px;overflow-wrap:anywhere}
  .tray > :first-child {flex:1 1 190px}
  .card__actions { flex-wrap:wrap; font-size:13px; justify-content:space-between }
  .card__actions label,summary {cursor:pointer;padding:7px 0}
  .card__actions details[open] {width:100%}
  .card__body { min-width:0; overflow-wrap:anywhere; padding:16px; gap:9px; }
  .card__desc {display:-webkit-box;-webkit-line-clamp:3;line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
  .card .star {color:#92520b;min-width:40px;min-height:40px}
  .card .btn,.quick .btn {min-height:42px;font-size:13px}
  .preview {padding:10px;background:linear-gradient(135deg,#e1edf0,#f4f6fb)}
  .preview img {min-height:0;filter:drop-shadow(0 2px 3px #21354922)}
  .library__main,.library__body,.library__side,.library__brand,.library__search,.card,.cards {min-width:0}
  .card,.library__heading,.tray {overflow-wrap:anywhere}
  .library__heading {flex-wrap:wrap}
  .cards:not(.cards--compact) {grid-template-columns:repeat(auto-fill,minmax(min(100%,285px),1fr))}
  #result-heading,.card__actions button {scroll-margin-top:145px}
  .library :focus-visible {outline:3px solid #1859aa;outline-offset:2px}
  @media(max-width:1100px) {.library__top {position:static}}
  @media (max-width: 900px) {
    .library__side:not(.expanded){display:none}
    .narrow{display:inline-block}
    .library__search {flex-basis:100%;max-width:none}
    .library__search input {min-width:0}
    .library__brand p {display:none}
    .library__top {gap:6px;justify-content:flex-start}
    .library__brand h1 {font-size:16px}
    .print {margin-left:0}
    .pager {flex-wrap:wrap}
    .library__body { grid-template-columns: 1fr; }
    .library__side { max-height: none; border-right: 0; border-bottom: 1px solid #dbe3ee; }
    .card--compact { flex-direction: column; }
    .card--compact .preview { width: 100%; }
  }
  @media (prefers-reduced-motion: reduce) {
    .card { transition: none; }
  }
</style>
