<script lang="ts">
  import type { AppInfo, CreationMode, LibraryStats } from "../types";
  import { language, setLanguage, strings, type UiStrings } from "../i18n";
  import {
    clearRecent,
    loadRecent,
    removeRecent,
    type RecentDoc,
  } from "../recent";

  interface Props {
    stats: LibraryStats | null;
    appInfo: AppInfo | null;
    onCreate: (mode: CreationMode) => void;
    onOpenDocument: () => void;
    onOpenRecent: (path: string) => void;
    onOpenLibrary: () => void;
    onOpenPackages: () => void;
    onOpenStory: () => void;
    onOpenSettings: () => void;
    /// Nella schermata iniziale del Creator si possono raggiungere la
    /// Gestione utenti e l'area Utilizzatore senza aprire un documento.
    creatorMode?: boolean;
    onOpenUsers?: () => void;
    onExitCreator?: () => void;
    /// Visibile solo nelle build di sviluppo avviate con `npm run dev:library`.
    developerMode?: boolean;
    onOpenDeveloperLibrary?: () => void;
    /// Versione PWA: senza motore nativo restano attive solo le funzioni che
    /// il browser può eseguire davvero. Le altre non vengono mostrate.
    webMode?: boolean;
  }

  let {
    stats,
    appInfo,
    onCreate,
    onOpenDocument,
    onOpenRecent,
    onOpenLibrary,
    onOpenPackages,
    onOpenStory,
    onOpenSettings,
    creatorMode = false,
    onOpenUsers,
    onExitCreator,
    developerMode = false,
    onOpenDeveloperLibrary,
    webMode = false,
  }: Props = $props();

  type Card = {
    mode: CreationMode;
    key: keyof UiStrings["cards"];
    icon: string;
  };

  const icon = {
    pen: '<svg viewBox="0 0 48 48" aria-hidden="true"><path d="M8 40l3-9 21-21 6 6-21 21-9 3z" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linejoin="round"/><path d="M28 14l6 6" stroke="currentColor" stroke-width="2.4"/></svg>',
    grid: '<svg viewBox="0 0 48 48" aria-hidden="true"><rect x="7" y="7" width="14" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="2.4"/><rect x="27" y="7" width="14" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="2.4"/><rect x="7" y="27" width="14" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="2.4"/><rect x="27" y="27" width="14" height="14" rx="3" fill="none" stroke="currentColor" stroke-width="2.4"/></svg>',
    calendar:
      '<svg viewBox="0 0 48 48" aria-hidden="true"><rect x="7" y="10" width="34" height="31" rx="4" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M7 20h34M16 6v8M32 6v8" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/><circle cx="17" cy="27" r="2" fill="currentColor"/><circle cx="25" cy="27" r="2" fill="currentColor"/><circle cx="33" cy="27" r="2" fill="currentColor"/></svg>',
    token: '<svg viewBox="0 0 48 48" aria-hidden="true"><circle cx="17" cy="24" r="10" fill="none" stroke="currentColor" stroke-width="2.4"/><circle cx="34" cy="24" r="8" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M11 24h3M31 24h3" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>',
    steps: '<svg viewBox="0 0 48 48" aria-hidden="true"><path d="M9 36h9v-8h9v-8h9V9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linejoin="round"/><circle cx="9" cy="36" r="3" fill="currentColor"/><circle cx="40" cy="9" r="3" fill="currentColor"/></svg>',
    spark: '<svg viewBox="0 0 48 48" aria-hidden="true"><path d="M24 6l4 12 12 4-12 4-4 12-4-12-12-4 12-4 4-12z" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linejoin="round"/><path d="M37 32l1.6 4.4L43 38l-4.4 1.6L37 44l-1.6-4.4L31 38l4.4-1.6L37 32z" fill="currentColor"/></svg>',
    free: '<svg viewBox="0 0 48 48" aria-hidden="true"><rect x="6" y="9" width="36" height="24" rx="4" fill="none" stroke="currentColor" stroke-width="2.4"/><path d="M15 40h18M24 33v7" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/><path d="M16 25l6-6 5 5 6-8" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/></svg>',
  };

  const cards: Card[] = [
    { mode: "word", key: "word", icon: icon.pen },
    { mode: "grid", key: "grid", icon: icon.grid },
    { mode: "schedule", key: "schedule", icon: icon.calendar },
    { mode: "aba", key: "aba", icon: icon.token },
    { mode: "teacch", key: "teacch", icon: icon.steps },
    { mode: "smart", key: "smart", icon: icon.spark },
    { mode: "free", key: "free", icon: icon.free },
  ];

  /// Nella PWA restano solo i percorsi che il browser può eseguire senza il
  /// motore nativo: l'editor di testo. Tabelle, agende, materiali e libreria
  /// richiedono SQLite, i pittogrammi e gli esportatori Rust.
  const visibleCards = $derived(webMode ? cards.filter((card) => card.mode === "word") : cards);

  // Dizionario reattivo: cambiare lingua ridisegna subito tutta la schermata.
  const copy = $derived(strings[$language]);

  /// Nella PWA il percorso «word» è l'editor di testo del browser: non
  /// promette pittogrammi che qui non esistono.
  const webWordCard = $derived(
    $language === "en-GB"
      ? {
          title: "CAA word processor",
          description: "Write, format and lay out text in the browser.",
          detail: "Pictograms come from the public ARASAAC API: an internet connection is required.",
        }
      : {
          title: "Word Processor CAA",
          description: "Scrivi, formatta e impagina il testo nel browser.",
          detail: "I pittogrammi arrivano dalla API pubblica ARASAAC: serve la connessione.",
        }
  );

  function cardText(key: keyof UiStrings["cards"]) {
    return webMode && key === "word" ? webWordCard : copy.cards[key];
  }

  let recent = $state<RecentDoc[]>([]);

  $effect(() => {
    recent = loadRecent();
  });

  function dropRecent(event: MouseEvent, path: string) {
    event.stopPropagation();
    removeRecent(path);
    recent = loadRecent();
  }

  function wipeRecent() {
    clearRecent();
    recent = loadRecent();
  }

  function when(ts: number): string {
    const date = new Date(ts);
    const today = new Date();
    const sameDay =
      date.getDate() === today.getDate() &&
      date.getMonth() === today.getMonth() &&
      date.getFullYear() === today.getFullYear();
    return sameDay
      ? `${copy.today} ${date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`
      : date.toLocaleDateString();
  }
</script>

<div class="home">
  <header class="home__top">
    <div class="home__brand">
      <span class="home__mark" aria-hidden="true">{@html icon.pen}</span>
      <div>
        <h1>CAA Writer</h1>
        <p class="home__tagline">{copy.tagline}</p>
      </div>
    </div>
    <div class="home__actions">
      <div class="lang-switch" role="group" aria-label={copy.languageLabel}>
        <button
          class="btn"
          class:btn--solid={$language === "it"}
          aria-pressed={$language === "it"}
          onclick={() => setLanguage("it")}>Italiano</button
        >
        <button
          class="btn"
          class:btn--solid={$language === "en-GB"}
          aria-pressed={$language === "en-GB"}
          onclick={() => setLanguage("en-GB")}>English (UK)</button
        >
      </div>
      {#if !webMode}
        <button class="btn" onclick={onOpenDocument}>{copy.openDocument}</button>
        <button class="btn" onclick={onOpenLibrary}>{copy.library}</button>
        <button class="btn" onclick={onOpenPackages}>{copy.packages}</button>
      {/if}
      {#if developerMode && onOpenDeveloperLibrary}
        <button class="btn btn--dev" onclick={onOpenDeveloperLibrary} title="Solo versione di sviluppo">
          Libreria DEV
        </button>
      {/if}
      <button class="btn" onclick={onOpenSettings}>{copy.settings}</button>
      {#if creatorMode && onOpenUsers && !webMode}
        <button class="btn" onclick={onOpenUsers}>Gestione utenti</button>
      {/if}
      {#if creatorMode && onExitCreator}
        <button class="btn btn--ghost" onclick={onExitCreator}>Torna all'Utilizzatore</button>
      {/if}
    </div>
  </header>

  <main class="home__main">
    {#if webMode}
      <section class="web-notice" aria-labelledby="web-notice-title">
        <h2 id="web-notice-title" class="home__heading">Versione web installabile</h2>
        <p class="web-notice__text">
          La PWA funziona offline e si installa dal browser (Chrome, Edge, Safari su iPad).
          Restano attive le funzioni che il browser può eseguire davvero: scrittura,
          formattazione, impaginazione del foglio, stampa, lettura vocale e controllo delle
          maiuscole. I pittogrammi sono cercati nella API pubblica di ARASAAC: servono la
          connessione e la prima ricerca online.
        </p>
        <ul class="web-notice__list">
          <li>Il testo resta nel browser: «Scarica copia .txt» nell'editor ne conserva una
            copia sul dispositivo. Senza rete il testo si scrive e si stampa normalmente.</li>
          <li>
            Libreria dei materiali, pacchetti e voci richiedono l'app desktop: non sono
            mostrati qui per non simulare funzioni assenti. «Stampa / PDF» usa la finestra di
            stampa del browser, da cui si può salvare in PDF.
          </li>
          <li>
            Pittogrammi ARASAAC di Sergio Palao per il Governo d'Aragona, licenza
            CC BY-NC-SA 4.0. Le ricerche sono memorizzate nel browser per non ripeterle;
            le immagini richiedono la rete.
          </li>
        </ul>
      </section>
    {/if}

    <section aria-labelledby="create-title">
      <h2 id="create-title" class="home__heading">{copy.createTitle}</h2>
      <div
        class="cards"
        style={webMode ? "grid-template-columns:minmax(0,560px)" : undefined}
      >
        {#each visibleCards as card (card.mode)}
          <button class="card" class:card--main={card.mode === "word"} onclick={() => onCreate(card.mode)}>
            <span class="card__icon" aria-hidden="true">{@html card.icon}</span>
            <span class="card__title">{cardText(card.key).title}</span>
            <span class="card__text">{cardText(card.key).description}</span>
            <span class="card__detail">{cardText(card.key).detail}</span>
          </button>
        {/each}
      </div>
    </section>

    {#if !webMode}
    <section class="story-cta" aria-labelledby="story-cta-title">
      <div>
        <h2 id="story-cta-title">Crea una storia illustrata in CAA</h2>
        <p>
          Genera una storia multipagina con scene vettoriali, testo CAA, pittogrammi indipendenti,
          collegamenti e player. Ogni elemento resta modificabile nell'editor.
        </p>
      </div>
      <button class="story-cta__button" onclick={onOpenStory}>Apri Story Studio <span aria-hidden="true">›</span></button>
    </section>

    <section class="library-cta" aria-labelledby="library-cta-title">
      <div>
        <h2 id="library-cta-title">{copy.library}</h2>
        <p>
          Comunicazione, storie, agende, TEACCH, schede didattiche e giochi: cerca per obiettivo,
          competenza o sinonimo e apri un'anteprima fedele prima di scegliere.
        </p>
      </div>
      <button class="library-cta__button" onclick={onOpenLibrary}>
        Sfoglia la libreria <span aria-hidden="true">›</span>
      </button>
    </section>
    {/if}

    {#if !webMode}
    <section aria-labelledby="recent-title">
      <div class="home__section-head">
        <h2 id="recent-title" class="home__heading">{copy.recentTitle}</h2>
        {#if recent.length > 0}
          <button class="link-btn" onclick={wipeRecent}>{copy.clearRecent}</button>
        {/if}
      </div>
      {#if recent.length === 0}
        <p class="home__empty">{copy.recentEmpty}</p>
      {:else}
        <div class="recent">
          {#each recent as doc (doc.path)}
            <div class="recent__item">
              <button class="recent__open" onclick={() => onOpenRecent(doc.path)}>
                <span class="recent__head">
                  <strong>{doc.title}</strong>
                  <span class="recent__when">{when(doc.at)}</span>
                </span>
                <span class="recent__excerpt">{doc.excerpt || copy.noText}</span>
              </button>
              <button
                class="recent__remove"
                aria-label={`Rimuovi ${doc.title} dall'elenco`}
                title="Rimuovi dall'elenco (il file non viene cancellato)"
                onclick={(event) => dropRecent(event, doc.path)}>×</button
              >
            </div>
          {/each}
        </div>
      {/if}
    </section>
    {/if}

    {#if !webMode}
    <section class="home__library" aria-labelledby="library-entry-title">
      <div class="home__library-copy">
        <h2 id="library-entry-title" class="home__heading">{copy.libraryCardTitle}</h2>
        <p>{copy.libraryCardDescription}</p>
      </div>
      <button class="btn btn--solid home__library-action" onclick={onOpenLibrary}>
        {copy.libraryCardAction}
      </button>
    </section>
    {/if}
  </main>

  <footer class="home__footer">
    {#if stats}
      <span>{copy.footerStats(stats)}</span>
      <span>{copy.footerPacks(stats)}</span>
    {:else}
      <span>{copy.footerLicense}</span>
    {/if}
    {#if appInfo}
      <span class="home__version">v{appInfo.version} · {appInfo.platform}</span>
    {/if}
  </footer>
</div>

<style>
  .home {
    min-height: calc(100vh - var(--explicit-warning-height, 0px));
    display: flex;
    flex-direction: column;
    gap: 22px;
    /* Il pulsante «Controlli» è fisso in basso a sinistra: spazio per non
       coprire l'ultima riga del piè di pagina. */
    padding: 26px clamp(16px, 4vw, 54px) 76px;
    background: var(--bg, #f7f8fa);
  }

  .home__top {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    align-items: center;
    justify-content: space-between;
  }

  .home__brand {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .home__brand h1 {
    margin: 0;
    font-size: 1.5rem;
    letter-spacing: -0.02em;
  }

  .home__tagline {
    margin: 2px 0 0;
    font-size: 0.86rem;
    color: var(--muted, #5b6472);
  }

  .home__mark {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 14px;
    color: #fff;
    background: linear-gradient(140deg, #2f6fed, #1c4fbe);
    box-shadow: 0 6px 16px rgba(28, 79, 190, 0.28);
  }

  .home__mark :global(svg) {
    width: 30px;
    height: 30px;
  }

  .home__actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .home__main {
    display: flex;
    flex-direction: column;
    gap: 26px;
    max-width: 1180px;
    width: 100%;
    margin: 0 auto;
  }

  .home__heading {
    margin: 0 0 10px;
    font-size: 1.02rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted, #5b6472);
  }

  .story-cta {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    padding: 20px 22px;
    border-radius: 16px;
    background: linear-gradient(120deg, #1d4ed8, #0f766e);
    color: #fff;
    box-shadow: 0 10px 26px #1d4ed833;
  }
  .story-cta h2 { margin: 0 0 4px; font-size: 20px; }
  .story-cta p { margin: 0; max-width: 720px; font-size: 13px; color: #dbeafe; }
  .story-cta__button {
    border: 0;
    border-radius: 10px;
    background: #fff;
    color: #1e3a8a;
    font: inherit;
    font-weight: 700;
    padding: 10px 16px;
    cursor: pointer;
  }
  .story-cta__button:hover { background: #eff6ff; }

  .library-cta {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    padding: 20px 22px;
    border-radius: 16px;
    background: linear-gradient(120deg, #0f766e, #115e59);
    color: #fff;
    box-shadow: 0 10px 26px #0f766e33;
  }
  .library-cta h2 { margin: 0 0 4px; font-size: 20px; }
  .library-cta p { margin: 0; max-width: 720px; font-size: 13px; color: #d1fae5; }
  .library-cta__button {
    border: 0;
    border-radius: 10px;
    background: #fff;
    color: #115e59;
    font: inherit;
    font-weight: 700;
    padding: 10px 16px;
    cursor: pointer;
  }
  .library-cta__button:hover { background: #ecfdf5; }

  .home__section-head {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
    justify-content: space-between;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(232px, 1fr));
    gap: 14px;
  }

  /* PWA: un solo percorso disponibile, senza allargarlo a tutta la pagina.
     La larghezza è impostata inline perché il compilatore Svelte elimina i
     selettori delle classi che compaiono solo in un'espressione. */

  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    text-align: left;
    padding: 18px;
    border-radius: 16px;
    border: 1px solid var(--line, #d8dde6);
    background: var(--panel, #fff);
    color: inherit;
    cursor: pointer;
    transition: transform 0.12s ease, box-shadow 0.12s ease, border-color 0.12s ease;
    min-height: 176px;
  }

  .card:hover,
  .card:focus-visible {
    transform: translateY(-2px);
    border-color: #2f6fed;
    box-shadow: 0 10px 24px rgba(24, 39, 75, 0.12);
  }

  .card--main {
    border-color: #2f6fed;
    background: linear-gradient(170deg, #eef4ff, #fff 62%);
  }

  .card__icon {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 12px;
    background: #eaf0ff;
    color: #1c4fbe;
    margin-bottom: 4px;
  }

  .card__icon :global(svg) {
    width: 28px;
    height: 28px;
  }

  .card__title {
    font-weight: 700;
    font-size: 1.02rem;
  }

  .card__text {
    font-size: 0.88rem;
    line-height: 1.4;
  }

  .card__detail {
    margin-top: auto;
    font-size: 0.76rem;
    color: var(--muted, #5b6472);
  }

  .home__empty {
    margin: 0;
    font-size: 0.88rem;
    color: var(--muted, #5b6472);
  }

  .recent {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 12px;
  }

  .recent__item {
    position: relative;
    display: flex;
    border: 1px solid var(--line, #d8dde6);
    border-radius: 12px;
    background: var(--panel, #fff);
    overflow: hidden;
  }

  .recent__open {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 14px;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
    color: inherit;
  }

  .recent__head {
    display: flex;
    gap: 8px;
    align-items: baseline;
    justify-content: space-between;
  }

  .recent__when {
    font-size: 0.72rem;
    color: var(--muted, #5b6472);
    white-space: nowrap;
  }

  .recent__excerpt {
    font-size: 0.8rem;
    line-height: 1.35;
    color: var(--muted, #5b6472);
    display: -webkit-box;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .recent__remove {
    width: 34px;
    border: 0;
    border-left: 1px solid var(--line, #d8dde6);
    background: none;
    color: var(--muted, #5b6472);
    cursor: pointer;
    font-size: 1rem;
  }

  .recent__remove:hover {
    background: #f3f5f9;
  }

  .home__library {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: center;
    justify-content: space-between;
    margin-top: 6px;
    padding: 20px 22px;
    border: 1px solid var(--line, #d8dde6);
    border-radius: 16px;
    background: linear-gradient(135deg, #ffffff 0%, #f0fdfa 100%);
  }

  .home__library-copy {
    max-width: 720px;
  }

  .home__library-copy p {
    margin: 4px 0 0;
    color: var(--muted, #5b6472);
    font-size: 0.86rem;
  }

  .home__library-action {
    white-space: nowrap;
  }

  .link-btn {
    background: none;
    border: 0;
    padding: 2px;
    font-size: 0.8rem;
    color: #1c4fbe;
    text-decoration: underline;
    cursor: pointer;
  }

  .home__footer {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    margin-top: auto;
    padding-top: 10px;
    font-size: 0.78rem;
    color: var(--muted, #5b6472);
    border-top: 1px solid var(--line, #d8dde6);
  }

  .home__version {
    margin-left: auto;
  }

  .btn--dev {
    border-color: #0f766e;
    color: #0f766e;
    font-weight: 700;
  }

  /* Versione PWA: cosa resta attivo e perché il resto non c'è. */
  .web-notice {
    display: grid;
    gap: 8px;
    padding: 16px 18px;
    border: 1px solid #99f6e4;
    border-radius: 16px;
    background: linear-gradient(135deg, #f0fdfa 0%, #ecfeff 100%);
  }

  .web-notice .home__heading {
    margin: 0;
    color: #115e59;
  }

  .web-notice__text {
    margin: 0;
    max-width: 920px;
    font-size: 0.9rem;
    line-height: 1.5;
    color: #134e4a;
  }

  .web-notice__list {
    display: grid;
    gap: 4px;
    margin: 0;
    padding-left: 18px;
    font-size: 0.84rem;
    line-height: 1.45;
    color: #155e75;
  }

  /* Tablet: due colonne leggibili e intestazione che non comprime i pulsanti. */
  @media (max-width: 1024px) {
    .home__top {
      align-items: flex-start;
    }

    .cards {
      grid-template-columns: repeat(auto-fit, minmax(238px, 1fr));
    }
  }

  @media (max-width: 720px) {
    .cards {
      grid-template-columns: 1fr;
    }

    .card {
      min-height: 0;
    }
  }
</style>
