<script lang="ts">
  import { explicitSymbol, explicitOnline, isExplicitContent } from "../content-filter";
  import { onDestroy } from "svelte";
  import { api, isTauri } from "../api";
  import { preparePanelPictogram } from "../pictogram-search";
  import type { Alternative, OnlineResult, UniversalElement, UniversalGridCell } from "../types";

  let { target, locked, onApply, showExplicit }: {
    target: UniversalElement | UniversalGridCell;
    showExplicit: boolean;
    locked: boolean;
    onApply: (item: Alternative) => void;
  } = $props();

  type Choice = Alternative | (OnlineResult & { thumb?: string });
  let query = $state("");
  let results = $state.raw<Choice[]>([]);
  let candidate = $state.raw<Choice | null>(null);
  const blocked = $derived(!showExplicit && (isExplicitContent(query) ||
    explicitSymbol(target)));
  function visible(item: Choice) {
    return showExplicit || (!blocked && !("symbol_id" in item ? explicitSymbol(item) : explicitOnline(item)));
  }
  const visibleResults = $derived(results.filter(visible));
  let busy = $state(false);
  let note = $state("");
  let revision = 0;
  onDestroy(() => { revision++; });

  function reset() {
    revision++;
    results = [];
    candidate = null;
    busy = false;
    note = "";
  }

  function media(image?: string | null, svg?: string | null) {
    return image || (svg ? "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg) : "");
  }

  async function search(online: boolean) {
    const term = query.trim();
    if (!term || busy || locked || blocked) return;
    reset();
    if (!isTauri()) {
      note = "La ricerca richiede l’app desktop.";
      return;
    }
    const request = revision;
    busy = true;
    try {
      if (!online) {
        const response = await api.searchSymbols(term, 18, 0, null, false);
        if (request !== revision) return;
        results = response.items;
        if (!results.length) note = "Nessun risultato locale. Prova un altro termine.";
      } else {
        const response = await api.searchOnlinePictograms([term], false);
        if (request !== revision) return;
        const items = await Promise.all(response.results.filter(visible).slice(0, 12).map(async item => {
          const thumb = await api.onlineThumbnail(item.thumbnail_url ?? item.image_url).catch(() => undefined);
          return { ...item, thumb };
        }));
        if (request !== revision) return;
        results = items;
        note = response.warnings[0] ?? (items.length ? "" : "Nessun risultato online.");
      }
    } catch (error) {
      if (request === revision) note = String(error);
    } finally {
      if (request === revision) busy = false;
    }
  }

  async function prepare() {
    const item = candidate;
    if (!item || locked || busy || !visible(item)) return;
    const request = revision;
    busy = true;
    note = "";
    try {
      const prepared = "symbol_id" in item
        ? await preparePanelPictogram(item)
        : await api.saveOnlinePictogram(item, query.trim() || item.title, "Ricerca online");
      if (request !== revision || locked) return;
      if (!prepared.image && !prepared.svg) {
        note = "Immagine non disponibile. Il simbolo attuale resta invariato.";
        return;
      }
      candidate = prepared;
    } catch (error) {
      if (request === revision) note = String(error);
    } finally {
      if (request === revision) busy = false;
    }
  }
</script>

<section class="review" aria-label="Confronto pittogrammi">
  <h4>Pittogramma</h4>
  {#if locked}
    <p class="hint">Elemento bloccato. Il pittogramma è protetto.</p>
  {:else}
    <div class="elem-symbol-search">
      <input bind:value={query} oninput={reset} aria-label="Cerca un pittogramma" placeholder="Parola o attività"
        onkeydown={(event) => {
          if (event.key === "Enter" && !event.isComposing) {
            event.preventDefault();
            void search(false);
          }
        }} />
      <button class="btn" disabled={!query.trim() || busy} onclick={() => search(false)}>Cerca qui</button>
    </div>
    <div class="actions">
      {#if target.text.trim()}
        <button class="btn" disabled={busy} onclick={() => { query = target.text; void search(false); }}>Usa testo</button>
      {/if}
      <button class="btn" disabled={!query.trim() || busy} onclick={() => search(true)}>Cerca online</button>
    </div>
    <div role="status" class="hint">{busy ? "Caricamento…" : note}</div>
    {#if blocked || (results.length && !visibleResults.length)}
      <p class="hint">Pittogrammi nascosti dal filtro dei contenuti espliciti.</p>
    {/if}
    {#if candidate && visible(candidate)}
      {@const item = candidate}
      {@const local = "symbol_id" in item}
      {@const preview = local ? media(item.image, item.svg) : item.thumb}
      <div class="pair">
        <figure>
          <figcaption>Attuale</figcaption>
          {#if target.image_asset || target.svg}
            <img src={media(target.image_asset, target.svg)} alt={target.text || "Simbolo attuale"} />
          {:else}<span>Immagine assente</span>{/if}
          <small>{target.symbol_id ?? "Senza ID"}</small>
        </figure>
        <figure class="proposal">
          <figcaption>Proposta</figcaption>
          {#if preview}<img src={preview} alt={local ? item.label : item.title} />{:else}<span>Da caricare</span>{/if}
          <small>{local ? item.symbol_id : item.id}</small>
        </figure>
      </div>
      <div aria-live="polite">
        <strong>{local ? item.label : item.title}</strong>
        {#if local && item.meaning && item.meaning !== item.label}<p>{item.meaning}</p>{/if}
        <p>{local ? item.pack_name : item.source} · {item.author || "Autore da verificare"} · {item.license || "Licenza da verificare"}</p>
        {#if target.text}<p>Testo mantenuto · {target.text}</p>{/if}
        {#if target.spoken_text}<p>Voce mantenuta · {target.spoken_text}</p>{/if}
      </div>
      <div class="actions">
        <button class="btn" disabled={busy} onclick={() => { candidate = null; }}>Annulla</button>
        {#if local && preview}
          <button class="btn btn--solid" disabled={busy} onclick={() => { onApply(item); reset(); query = ""; }}>Applica</button>
        {:else}
          <button class="btn" disabled={busy} onclick={prepare}>Scarica e verifica</button>
        {/if}
      </div>
    {/if}
    {#if visibleResults.length}
      <div class="elem-symbol-grid">
        {#each visibleResults as item}
          {@const local = "symbol_id" in item}
          {@const preview = local ? media(item.image, item.svg) : item.thumb}
          <button class="elem-symbol" aria-pressed={candidate === item} disabled={busy} onclick={() => { candidate = item; }}>
            <span class="elem-symbol__media">
              {#if preview}<img src={preview} alt="" />{:else}Da caricare{/if}
            </span>
            <span>{local ? item.label : item.title}</span>
            <small>{local ? item.pack_id : item.source}</small>
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  .review { min-width: 0; overflow-wrap: anywhere; font-size: .82rem; }
  .review p { margin: .35rem 0; }
  .actions { display: flex; flex-wrap: wrap; gap: .35rem; margin-block: .45rem; }
  .pair { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .4rem; margin-block: .6rem; }
  figure { margin: 0; padding: .45rem; display: grid; justify-items: center; align-items: center; gap: .3rem; text-align: center; border: 1px solid var(--border); border-radius: 12px; }
  figure img { background: white; width: 100%; aspect-ratio: 1; object-fit: contain; border-radius: 6px; }
  .proposal, .elem-symbol[aria-pressed=true] { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
  .elem-symbol-grid { max-height: 34vh; overflow-y: auto; padding: 3px; }
  .elem-symbol { min-width: 0; font-size: .76rem; }
  .review button:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
</style>
