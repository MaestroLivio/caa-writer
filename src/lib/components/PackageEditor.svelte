<script lang="ts">
  import AssetRights from "./AssetRights.svelte";
  import { api } from "../api";
  import type { AssetReview, DeveloperPackage } from "../types";
  let { pkg, packages, onSaved }: {
    pkg: DeveloperPackage; packages: DeveloperPackage[]; onSaved: () => Promise<void>;
  } = $props();

  const tabs = ["Informazioni", "Ordine", "Percorsi", "Varianti", "Copertina", "Diritti", "Controlli"];
  type Command = Record<string, unknown>;
  type Review = Awaited<ReturnType<typeof api.packageReview>>;
  let tab = $state(tabs[0]);
  let current = $state.raw<Review | null>(null);
  let draft = $state.raw<{command: Command; result: Review} | null>(null);
  let busy = $state(false);
  let error = $state("");
  let id = $state("");
  let name = $state("");
  let description = $state("");
  let order = $state<string[]>([]);
  let destination = $state("");
  let routeId = $state("");
  let routeLabel = $state("");
  let route = $state<string[]>([]);
  let addition = $state("");
  let page = $state("");
  let family = $state("");
  let support = $state("");
  let exception = $state("");
  let related = $state("");
  let author = $state("");
  let source = $state("");
  let license = $state("");
  let constraints = $state("");
  const names = $derived(new Map(packages.flatMap(p => p.documents.map(d => [d.id,d.title] as const))));
  const title = (key: string) => names.get(key) ?? key;

  function reset() { draft = null; error = ""; }

  function variant(key: string) {
    const v = current?.package.variants[key];
    family = v?.family_id ?? "";
    support = v?.support ?? "";
    exception = v?.local_exception ?? "";
    related = v?.related.join(", ") ?? "";
  }

  async function inspect(key = "", audit = false) {
    reset();
    busy = true;
    try {
      const result = await api.packageReview(pkg.id, tab==="Diritti" ? {op:"audit_rights"} : audit ? {op:"audit"} :
        key ? {op:"inspect",document_id:key} : {op:"inspect"});
      current = result;
      name = result.package.name;
      description = result.package.description;
      order = [...result.order];
      id = key || order[0] || "";
      destination = packages.find(p => p.id !== pkg.id)?.id ?? "";
      page = result.pages[0] ?? "";
      variant(id);
      const credit = result.package.attribution;
      author = credit?.author ?? "";
      source = credit?.source ?? "";
      license = credit?.license ?? "";
      constraints = credit?.constraints ?? "";
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }

  function pickRoute(key: string) {
    reset();
    routeId = key;
    const path = current?.package.paths[key];
    routeLabel = path?.label ?? "";
    route = [...(path?.documents ?? [])];
    addition = "";
  }

  function selectTab(value: string) {
    pickRoute("");
    const key = value === "Copertina" ? current?.package.cover?.document_id ?? id : "";
    current = null;
    tab = value;
    void inspect(key, value === "Controlli");
  }

  function move(delta: number) {
    reset();
    const i = order.indexOf(id);
    const j = i + delta;
    if (i < 0 || j < 0 || j >= order.length) return;
    [order[i],order[j]] = [order[j],order[i]];
  }

  async function propose(command: Command) {
    reset();
    busy = true;
    try {
      const frozen = JSON.parse(JSON.stringify(command));
      draft = {command:frozen, result:await api.packageReview(pkg.id, frozen)};
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }
  async function save() {
    if (!draft || busy) return;
    busy = true;
    try {
      await api.packageReview(pkg.id, draft.command, draft.result.revision);
      reset();
      await onSaved();
    } catch (e) { error = String(e); draft = null; }
    finally { busy = false; }
  }
</script>

<details ontoggle={e => { if (e.currentTarget.open && !current && !busy) void inspect(); }}>
  <summary>Modifica pacchetto <small>Bozza v3</small></summary>
  <div class="tabs">
    {#each tabs as t}
      <button disabled={busy} aria-pressed={tab === t} onclick={() => selectTab(t)}>{t}</button>
    {/each}
  </div>
  {#if busy}<p role="status">Verifica in corso…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if current}
    <fieldset disabled={busy} oninput={reset} onchange={reset}>
      <legend>{tab}</legend>
      {#if tab === "Informazioni"}
        <label>Nome<input bind:value={name} /></label>
        <label>Descrizione<textarea bind:value={description}></textarea></label>
        <button onclick={() => propose({op:"set_package_info",name,description})}>Rivedi informazioni</button>
      {:else if tab === "Percorsi"}
        <p>Collega documenti anche di pacchetti diversi. Ogni materiale resta nella sua posizione originale.</p>
        <label>Percorso
          <select onchange={e => pickRoute(e.currentTarget.value)}>
            <option value="">Nuovo percorso</option>
            {#each Object.entries(current.package.paths) as [key,path]}<option value={key}>{path.label}</option>{/each}
          </select>
        </label>
        <label>ID percorso<input bind:value={routeId} placeholder="routine-scuola" /></label>
        <label>Nome del percorso<input bind:value={routeLabel} /></label>
        <label>Materiale da collegare
          <select bind:value={addition}>
            <option value="">Scegli un documento</option>
            {#each packages as group}
              <optgroup label={group.name}>
                {#each group.documents as material}
                  <option value={material.id} disabled={route.includes(material.id)}>{material.title}</option>
                {/each}
              </optgroup>
            {/each}
          </select>
        </label>
        <button disabled={!addition || route.includes(addition)} onclick={() => {
          reset(); route = [...route,addition]; addition = "";
        }}>Aggiungi in fondo</button>
        <ol>
          {#each route as key,i (key)}
            <li>{title(key)}
              <button aria-label={"Sposta su " + title(key)} disabled={i === 0} onclick={() => {
                reset(); [route[i-1],route[i]] = [route[i],route[i-1]];
              }}>Su</button>
              <button aria-label={"Scollega " + title(key)} onclick={() => {
                reset(); route = route.filter(item => item !== key);
              }}>Scollega</button>
            </li>
          {/each}
        </ol>
        <button disabled={!route.length || !routeId || !routeLabel} onclick={() => propose({
          op:"set_path",path_id:routeId,path:{label:routeLabel,documents:route}
        })}>Rivedi percorso</button>
        {#if Object.prototype.hasOwnProperty.call(current.package.paths,routeId)}
          <button onclick={() => propose({op:"set_path",path_id:routeId,path:null})}>Rimuovi percorso</button>
        {/if}
      {:else if tab === "Ordine" || tab === "Varianti" || tab === "Copertina"}
        {#if order.length}
          <label>Documento
            <select value={id} onchange={e => {
              id = e.currentTarget.value;
              if (tab === "Copertina") void inspect(id);
              else variant(id);
            }}>
              {#each order as key,i (key)}<option value={key}>{i+1}. {title(key)}</option>{/each}
            </select>
          </label>
          {#if tab === "Ordine"}
            <div class="tabs">
              <button disabled={order.indexOf(id) <= 0} onclick={() => move(-1)}>Sposta su</button>
              <button disabled={order.indexOf(id) >= order.length-1} onclick={() => move(1)}>Sposta giù</button>
              <button onclick={() => propose({op:"reorder_path",order})}>Rivedi ordine</button>
            </div>
            <p aria-live="polite">Posizione {order.indexOf(id)+1} su {order.length} · {title(id)}</p>
            <label>Trasferisci in
              <select bind:value={destination}>
                {#each packages.filter(p => p.id !== pkg.id) as p}<option value={p.id}>{p.name}</option>{/each}
              </select>
            </label>
            <button disabled={!destination || order.join() !== current.order.join()}
              onclick={() => propose({op:"set_membership",document_id:id,destination})}>Rivedi trasferimento</button>
          {:else if tab === "Varianti"}
            <label>ID famiglia<input bind:value={family} placeholder="routine-scuola" /></label>
            <label>Livello di supporto<input bind:value={support} /></label>
            <label>Eccezione locale<input bind:value={exception} /></label>
            <label>Documenti correlati (ID separati da virgola)<input bind:value={related} /></label>
            <p>Altre varianti della famiglia · {order.filter(key => key !== id && current?.package.variants[key]?.family_id === family).map(title).join(", ") || "nessuna"}</p>
            <button onclick={() => propose({op:"link_variant",document_id:id,variant:{
              family_id:family,support,local_exception:exception,related:related.split(",").map(x=>x.trim()).filter(Boolean)
            }})}>Rivedi variante</button>
            {#if current.package.variants[id]}
              <button onclick={() => propose({op:"link_variant",document_id:id,variant:null})}>Scollega dalla famiglia</button>
            {/if}
          {:else}
            <label>Pagina<select bind:value={page}>{#each current.pages as key}<option>{key}</option>{/each}</select></label>
            <button disabled={!page} onclick={() => propose({op:"set_cover_page",cover:{document_id:id,page_id:page}})}>Prova copertina</button>
          {/if}
        {:else}<p>Questo pacchetto è vuoto.</p>{/if}
        {#if tab === "Copertina" && current.cover_svg}
          <button onclick={() => propose({op:"set_cover_page",cover:null})}>Rimuovi copertina</button>
          <figure><figcaption>Attuale</figcaption><img alt="Copertina attuale" src={"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(current.cover_svg)} /></figure>
        {/if}
      {:else if tab === "Diritti"}
        {#if current.rights}
          <AssetRights report={current.rights} {title} {propose} {reset}/>
        {:else}
          <p>Analisi allegati non disponibile in questa versione.</p>
        {/if}
        <h4>Attribuzione generale del pacchetto</h4>
        <label>Autore<input bind:value={author}/></label>
        <label>Fonte dell’opera<input type="url" bind:value={source}/></label>
        <label>Licenza<input bind:value={license}/></label>
        <label>Vincoli<input bind:value={constraints}/></label>
        <button onclick={() => propose({op:"set_attribution",attribution:{author,source,license,constraints}})}>Rivedi attribuzione</button>
      {:else if current.audit}
        {@const a = current.audit}
        <p>{a.packages} pacchetti · {a.documents} attivi · {a.retired} ritirati · {a.duplicates} duplicati · {a.orphans} orfani</p>
        <p>{a.unresolved.length} collegamenti da verificare · {a.index.filter(d => !d.preview_present).length} anteprime mancanti</p>
        {#each a.unresolved as link}<p>{link.from} → {link.target}</p>{/each}
      {/if}
    </fieldset>
    {#if draft}
      <section aria-label="Conferma della proposta">
        <h4>Proposta · {pkg.name}</h4>
        {#if draft.command.op === "reorder_path"}
          <ol>{#each draft.result.order as key}<li>{title(key)}</li>{/each}</ol>
        {:else if draft.command.op === "set_cover_page" && draft.result.cover_svg}
          <img alt="Copertina proposta" src={"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(draft.result.cover_svg)} />
        {:else if draft.command.op === "set_membership"}
          <p>{title(id)} → {packages.find(p => p.id === destination)?.name} · ultima posizione</p>
        {:else if draft.command.op === "set_package_info"}
          <p>{current.package.name} → {draft.result.package.name}</p>
          <p>{draft.result.package.description}</p>
        {:else if draft.command.op === "set_path"}
          {@const next = draft.result.package.paths[routeId]}
          {#if next}
            <p>{next.label} · {routeId}</p>
            <ol>{#each next.documents as key}<li>{title(key)}</li>{/each}</ol>
          {:else}<p>Rimozione del percorso {routeId}. I documenti restano nel catalogo.</p>{/if}
        {:else if draft.command.op === "link_variant"}
          {@const v = draft.result.package.variants[id]}
          <p>{title(id)} · {v ? v.family_id + " · " + v.support : "Scollega dalla famiglia"}</p>
          {#if v?.local_exception}<p>Eccezione · {v.local_exception}</p>{/if}
          {#if v?.related.length}<p>Collegamenti · {v.related.map(title).join(", ")}</p>{/if}
        {:else if draft.command.op === "review_asset"}
          {@const r = draft.command.record as AssetReview}
          {@const old = draft.result.previous_review}
          <p>{title(r.document_id)} · {r.asset}</p>
          <p>SHA-256 · {r.sha256}</p>
          {#if old}
            <p>Prima · {old.note}</p>
            {#if old.evidence}<p>{Object.values(old.evidence).join(" · ")}</p>{/if}
          {/if}
          <p>{r.evidence?"Fonte documentata":"Blocco"} · {r.note}</p>
          {#if r.evidence}
            <p>{r.evidence.author} · {r.evidence.holder} · {r.evidence.source}</p>
            <p>{r.evidence.license} · {r.evidence.license_url}</p>
            <p>Vincoli · {r.evidence.constraints}</p>
            <p>Modifiche · {r.evidence.modifications}</p>
          {/if}
        {:else if draft.command.op === "set_attribution" && draft.result.package.attribution}
          {@const c = draft.result.package.attribution}
          <p>{c.author} · {c.source}</p><p>{c.license} · {c.constraints}</p>
        {:else}
          <p>Rimuovi la copertina del pacchetto.</p>
        {/if}
        <p>La modifica riguarda la bozza. Potrai annullarla dalla cronologia.</p>
        <button class="save" disabled={busy} onclick={save}>Conferma nella bozza</button>
        <button disabled={busy} onclick={reset}>Annulla</button>
      </section>
    {/if}
    <p class="warning">Distribuzione sospesa · {(draft?.result ?? current).blockers.join(" · ")}</p>
  {/if}
</details>

<style>
  details { margin-bottom:16px; border:1px solid #a2b9c9; border-radius:14px; background:white; padding:14px; color:#183747; }
  summary { cursor:pointer; font-weight:650; }
  small { margin-left:8px; padding:3px 8px; border-radius:8px; background:#e2f1f3; }
  .tabs { display:flex; flex-wrap:wrap; gap:5px; margin:12px 0; }
  button, input, select, textarea { font:inherit; border:1px solid #94aab6; background:white; color:inherit; border-radius:7px; padding:8px; min-height:38px; max-width:100%; box-sizing:border-box; }
  button { cursor:pointer; }
  button:disabled { opacity:.55; cursor:default; }
  button[aria-pressed=true], .save { background:#135b63; color:white; }
  fieldset { border:0; margin:0; padding:0; min-width:0; }
  legend { font-weight:600; }
  label { display:grid; gap:4px; margin:10px 0; max-width:36rem; grid-template-columns:minmax(0,1fr); }
  p { overflow-wrap:anywhere; white-space:pre-wrap; font-size:14px; }
  .warning { color:#78460a; margin-bottom:0; }
  section { border-left:4px solid #135b63; padding:12px; margin-top:12px; background:#f0f7f8; }
  h4 { margin:0; }
  img { display:block; width:min(240px,100%); margin:8px 0; }
  ol { max-height:14rem; overflow:auto; }
</style>
