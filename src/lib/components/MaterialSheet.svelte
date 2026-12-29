<script lang="ts">
  import { onMount, tick } from "svelte";
  import { api } from "../api";
  import type { CatalogItem, LibraryPackageState, UniversalDocument } from "../types";

  let { items, installed, canEdit, onClose, onUse, onCategory, onPick, onCompare }: {
    items: CatalogItem[];
    installed: LibraryPackageState[];
    canEdit: boolean;
    onClose: () => void;
    onUse: (item: CatalogItem, readOnly: boolean) => void;
    onCategory: (id: string) => void;
    onPick: (item: CatalogItem) => void;
    onCompare: (pair: CatalogItem[]) => void;
  } = $props();

  let dialog: HTMLDialogElement;
  let outline = $state.raw<import("../types").PackageOutline | null>(null);
  let readingPackage = $state(false);
  let previousScroll = 0;
  let packageButton = $state<HTMLButtonElement>();
  async function explore() {
    readingPackage = true;
    try {
      previousScroll = dialog.scrollTop;
      outline = await api.libraryPackageOutline(primary.classification.category_id);
      await tick();
      dialog.scrollTop = 0;
      dialog.querySelector("h2")?.focus();
    } catch (e) {
      warning = String(e);
      dialog.scrollTop = 0;
    } finally { readingPackage = false; }
  }
  async function pickDocument(id: string) {
    try {
      const [item] = await api.libraryByIds([id]);
      if (!item) throw new Error("Materiale non più disponibile.");
      onPick(item);
    } catch (e) { warning=String(e);dialog.scrollTop=0; }
  }
  let docs = $state.raw<Record<string, UniversalDocument>>({});
  let links = $state.raw<CatalogItem[]>([]);
  let variants = $state.raw<CatalogItem[]>([]);
  let warning = $state("");
  let loading = $state(true);
  const primary = $derived(items[0]);
  const pair = $derived(items.length === 2);
  const pkg = $derived(installed.find(p => p.id === primary.classification.category_id));

  function help(item: CatalogItem) {
    switch (item.activity?.support) {
      case "checklist": return "Consulta l’elenco e verifica i passaggi completati.";
      case "sequenza verticale": return "Segui i passaggi dall’alto verso il basso.";
      case "sequenza lineare":
      case "striscia orizzontale": return "Segui i passaggi da sinistra a destra.";
      default: return item.classification.objective;
    }
  }

  onMount(() => {
    dialog.showModal();
    const first = primary;
    const activity = first.activity;
    void Promise.allSettled(items.map(async item => {
      const opened = await api.universalOpen(item.id,item.source_type);
      docs = {...docs, [item.id]:opened.document};
    })).then(results => {
      loading = false;
      if (results.some(r => r.status === "rejected")) warning = "Alcuni dettagli del file non sono disponibili.";
    });
    if (!pair) void (async () => {
      try {
        if (activity?.family_id) {
          const result = await api.librarySearch({family_id:activity.family_id,limit:60});
          variants = result.items.filter(item => item.id !== first.id);
          const fresh = result.items.find(item => item.id === first.id);
          const related = fresh?.activity?.related ?? activity.related;
          if (related.length) links = await api.libraryByIds(related);
        } else if (activity?.related.length) links = await api.libraryByIds(activity.related);
      } catch {
        warning = "Impossibile caricare tutti i materiali collegati.";
      }
    })();
    return () => dialog?.close();
  });

  async function close() {
    if (outline) {
      outline = null;
      await tick();
      dialog.scrollTop = previousScroll;
      packageButton?.focus({preventScroll:true});
      return;
    }
    dialog.close();
    await tick();
    onClose();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="material-heading" oncancel={e => {e.preventDefault();void close();}}>
  <header>
    <button onclick={close}>{outline ? "‹ Scheda" : "‹ Risultati"}</button>
    <span>Disponibile sul dispositivo</span>
  </header>
  <div class="content">
    {#if outline}
      <h2 tabindex="-1" id="material-heading">{pkg?.name ?? outline.name}</h2>
      <p>Versione {pkg?.installed_version || outline.version} · {outline.documents} materiali · {outline.pages} pagine</p>
      {#if warning}<p role="status">{warning}</p>{/if}
      <section>
        <h3>Nel pacchetto</h3>
        <p>{outline.subcategories.map(([name,count]) => name + " (" + count + ")").join(" · ")}</p>
        <p>Tempi e prerequisiti da verificare per ogni attività.</p>
        <button onclick={() => onCategory(outline!.id)}>Mostra tutti i materiali</button>
      </section>
      <h3>Apri una scheda</h3>
      <div class="actions">
        {#each outline.documents_detail as d (d.id)}
          <button onclick={() => pickDocument(d.id)}>{d.title}</button>
        {/each}
      </div>
    {:else}
    <h2 id="material-heading">{pair ? "Confronta i materiali" : primary.title}</h2>
    {#if warning}<p role="status">{warning}</p>{/if}
    <div class="columns" class:pair>
      {#each items as item (item.id)}
        {@const doc = docs[item.id]}
        <article>
          {#if pair}<h3>{item.title}</h3>{/if}
          <div class="page">
            {#if item.preview_svg}
              <img src={"data:image/svg+xml;charset=utf-8," + encodeURIComponent(item.preview_svg)} alt={"Prima pagina di " + item.title} />
            {:else}<p>Anteprima non disponibile</p>{/if}
          </div>
          <div class="facts">
            <h3>{item.activity?.support || item.classification.subcategory}</h3>
            <p>{help(item)}</p>
            <dl>
              <dt>Formato</dt><dd>{doc ? doc.page.size + (doc.page.orientation === "landscape" ? " orizzontale" : " verticale") : loading ? "Lettura…" : "Da verificare"} · {item.pages} {item.pages === 1 ? "pagina" : "pagine"}</dd>
              <dt>Uso</dt><dd>{item.classification.printable ? "Stampabile" : "Su schermo"}{item.classification.interactive ? " · Interattivo" : ""}</dd>
              <dt>Lettura</dt><dd>{item.classification.needs_symbols ? "Con pittogrammi" : "Testo"}{doc?.locale ? " · " + doc.locale : ""}</dd>
              {#if item.missing_symbols}<dt>Da verificare</dt><dd>{item.missing_symbols} simboli mancanti</dd>{/if}
            </dl>
            {#if !pair}
              <details>
                <summary>Crediti e fonti</summary>
                {#if doc?.licenses?.length}
                  {#each [...new Set(doc.licenses.map(c => [c.author,c.license,c.source_url].filter(Boolean).join(" · ") || "Attribuzione da verificare"))] as line}
                    <p>{line}</p>
                  {/each}
                {:else}<p>{loading ? "Lettura…" : "Nessuna attribuzione disponibile nel documento."}</p>{/if}
              </details>
            {/if}
            <div class="actions">
              <button class="primary" onclick={() => onUse(item,true)}>Usa</button>
              {#if canEdit && item.customizable !== false}
                <button onclick={() => onUse(item,false)}>Personalizza una copia</button>
              {/if}
            </div>
          </div>
        </article>
      {/each}
    </div>
    {#if !pair}
      {#if variants.length}
        <h3>Altre varianti</h3>
        {#each variants as other}
          <div class="row"><button onclick={() => onPick(other)}>{other.title}</button>
            <button onclick={() => onCompare([primary,other])}>Confronta</button></div>
        {/each}
      {/if}
      {#if links.length}
        <h3>Materiali correlati</h3>
        <div class="actions">{#each links as other}<button onclick={() => onPick(other)}>{other.title}</button>{/each}</div>
      {/if}
      <section>
        <h3>{pkg?.name ?? primary.classification.category}</h3>
        {#if pkg}<p>Versione {pkg.installed_version || pkg.bundled_version} · {pkg.documents} materiali</p>{/if}
        <p>Versione online non verificata</p>
        <button bind:this={packageButton} disabled={readingPackage} onclick={explore}>{readingPackage ? "Lettura…" : "Esplora il pacchetto"}</button>
      </section>
    {/if}
    {/if}
  </div>
</dialog>

<style>
  dialog { width:min(940px,94vw); max-width:94vw; max-height:90dvh; padding:0; border:0; border-radius:20px; color:#152e43; background:white; }
  dialog::backdrop {background:#0b223997}
  header,.actions,.row {display:flex;align-items:center;gap:8px;flex-wrap:wrap}
  header,.row {justify-content:space-between}
  header {position:sticky;top:0;background:#f3f8f8;padding:12px 20px;font-size:13px;border-bottom:1px solid #d5e4e6}
  .content {padding:clamp(12px,3vw,26px);overflow-wrap:anywhere}
  h2 {margin:0 0 18px;font-size:clamp(20px,3vw,28px)}
  h3 {margin:16px 0 8px;font-size:17px}
  .facts h3:first-letter {text-transform:uppercase}
  p,dl {font-size:14px;line-height:1.55}
  article,.columns {display:grid;min-width:0;gap:16px}
  article {grid-template-columns: minmax(0,1.1fr) minmax(0,1fr)}
  .pair {grid-template-columns:repeat(2,minmax(0,1fr))}
  .pair article {display:flex;flex-direction:column;gap:6px}
  .pair h3 {margin-top:0}
  .pair .page {height:clamp(210px,32vh,390px)}
  .page {display:grid;place-items:center;min-width:0;height:clamp(250px,46vh,520px);border-radius:14px;background:#edf3f6;padding:10px}
  img {width:100%;height:100%;min-height:0;object-fit:contain}
  dl {display:grid;grid-template-columns:auto 1fr;gap:8px 14px}
  dt {font-weight:600}
  dd {margin:0}
  summary {cursor:pointer;font-weight:600}
  button {background:white;color:#174e59;border:1px solid #aec5cc;border-radius:10px;min-height:44px;padding:8px 14px;font:inherit;font-size:14px;cursor:pointer}
  button:hover {background:#ecf7f6}
  .primary {background:#10685f;color:white;border-color:#10685f}
  .primary:hover {background:#0d534d}
  .actions,.row {margin-top:12px}
  section {margin-top:20px;padding:4px 16px 16px;background:#eef7f5;border-radius:12px}
  @media(max-width:670px){.pair,article {grid-template-columns:minmax(0,1fr)}header span{display:none}.row{align-items:stretch;flex-direction:column}}
</style>
