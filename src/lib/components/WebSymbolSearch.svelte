<script lang="ts">
  // Ricerca libera dei pittogrammi ARASAAC per la PWA.
  //
  // La API pubblica non richiede autenticazione e consente CORS; senza rete la
  // ricerca dichiara il problema invece di mostrare risultati finti. La scelta
  // manuale ha sempre la precedenza sulla simbolizzazione automatica.
  import { ARASAAC_CREDIT, searchPictograms } from "../web/arasaac";
  import type { WebPictogram } from "../web/arasaac";

  interface Props {
    word: string;
    language: "it" | "en-GB";
    onChoose: (pictogram: WebPictogram) => void;
    onClose: () => void;
  }

  let { word, language, onChoose, onClose }: Props = $props();

  // `word` è solo il valore iniziale: da lì in poi la casella è dell'utente.
  // svelte-ignore state_referenced_locally
  let query = $state(word);
  let results = $state<WebPictogram[]>([]);
  let busy = $state(false);
  let error = $state("");
  let input: HTMLInputElement | undefined = $state();

  const lang = $derived(language === "en-GB" ? "en" : "it");

  $effect(() => {
    input?.focus();
    input?.select();
  });

  async function run(value: string) {
    const term = value.trim();
    error = "";
    if (term.length < 2) {
      results = [];
      return;
    }
    busy = true;
    try {
      results = await searchPictograms(term, lang);
      if (results.length === 0) {
        error = `Nessun pittogramma ARASAAC per «${term}».`;
      }
    } catch (problem) {
      results = [];
      error =
        problem instanceof Error && /troppe richieste/i.test(problem.message)
          ? "ARASAAC ha ricevuto troppe richieste: riprova tra poco."
          : "Ricerca non riuscita: senza connessione i pittogrammi ARASAAC non sono disponibili.";
    } finally {
      busy = false;
    }
  }

  // La ricerca parte 350 ms dopo l'ultimo tasto: una richiesta per battuta,
  // non una per carattere. È l'unico punto che avvia la ricerca insieme al
  // pulsante «Cerca».
  $effect(() => {
    const term = query;
    const id = window.setTimeout(() => void run(term), 350);
    return () => window.clearTimeout(id);
  });
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === "Escape") onClose();
  }}
/>

<div class="symbol-search">
  <!-- Lo sfondo è un vero pulsante: chiude con il mouse e con la tastiera. -->
  <button
    class="symbol-search__backdrop"
    type="button"
    aria-label="Chiudi la ricerca"
    onclick={onClose}
  ></button>
  <div class="symbol-search__panel" role="dialog" aria-modal="true" aria-labelledby="symbol-search-title" tabindex="-1">
    <header class="symbol-search__head">
      <h2 id="symbol-search-title">Scegli un pittogramma</h2>
      <button class="btn btn--ghost" type="button" onclick={onClose} aria-label="Chiudi la ricerca">×</button>
    </header>

    <div class="symbol-search__row">
      <label for="symbol-search-query">Parola</label>
      <input
        id="symbol-search-query"
        bind:this={input}
        bind:value={query}
        onkeydown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            void run(query);
          } else if (event.key === "Escape") {
            onClose();
          }
        }}
      />
      <button class="btn" type="button" onclick={() => void run(query)} disabled={busy || query.trim().length < 2}>
        Cerca
      </button>
    </div>

    <p class="symbol-search__status" role="status" aria-live="polite">
      {#if busy}Ricerca in corso…{:else if error}{error}{:else if results.length}{results.length} pittogrammi{/if}
    </p>

    {#if results.length}
      <ul class="symbol-search__grid">
        {#each results as pictogram (pictogram.id)}
          <li>
            <button
              class="symbol-search__card"
              type="button"
              onclick={() => onChoose(pictogram)}
              title={`Usa «${pictogram.label}»`}
            >
              <img src={pictogram.url} alt={pictogram.label} loading="lazy" decoding="async" />
              <span>{pictogram.label}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    <footer class="symbol-search__credit">
      Pittogrammi ARASAAC · {ARASAAC_CREDIT.author} · {ARASAAC_CREDIT.owner} · {ARASAAC_CREDIT.license}.
      <a href={ARASAAC_CREDIT.url} target="_blank" rel="noreferrer noopener">arasaac.org</a>
    </footer>
  </div>
</div>

<style>
  .symbol-search {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
  }

  .symbol-search__backdrop {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: rgba(15, 23, 32, 0.45);
    cursor: pointer;
  }

  .symbol-search__panel {
    position: relative;
    width: min(720px, 100%);
    max-height: min(80vh, 640px);
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    background: var(--surface, #fff);
    color: inherit;
    border: 1px solid var(--border, #cfd6de);
    border-radius: 14px;
    box-shadow: 0 18px 40px rgba(15, 23, 32, 0.28);
  }

  .symbol-search__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .symbol-search__head h2 {
    margin: 0;
    font-size: 1rem;
  }

  .symbol-search__row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .symbol-search__row label {
    font-size: 0.85rem;
    color: var(--muted);
  }

  .symbol-search__row input {
    flex: 1 1 200px;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--border, #cfd6de);
    border-radius: 8px;
    font: inherit;
  }

  .symbol-search__status {
    margin: 0;
    min-height: 1.2em;
    font-size: 0.82rem;
    color: var(--muted);
  }

  .symbol-search__grid {
    list-style: none;
    margin: 0;
    padding: 2px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 8px;
    overflow-y: auto;
  }

  .symbol-search__card {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 6px;
    border: 1px solid var(--border, #cfd6de);
    border-radius: 10px;
    background: var(--surface-2, #f7f9fb);
    cursor: pointer;
  }

  .symbol-search__card:hover,
  .symbol-search__card:focus-visible {
    border-color: var(--accent, #2563eb);
    outline: none;
  }

  .symbol-search__card img {
    width: 100%;
    max-height: 88px;
    object-fit: contain;
    background: #fff;
    border-radius: 6px;
  }

  .symbol-search__card span {
    font-size: 0.74rem;
    line-height: 1.15;
    text-align: center;
    overflow-wrap: anywhere;
  }

  .symbol-search__credit {
    font-size: 0.72rem;
    color: var(--muted);
  }
</style>
