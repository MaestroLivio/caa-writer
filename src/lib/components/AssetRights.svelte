<script lang="ts">
  import type { AssetEvidence, RightsReport } from "../types";
  let { report, title, propose, reset }: {
    report: RightsReport;
    title: (id:string)=>string;
    propose: (op:Record<string,unknown>)=>void;
    reset: ()=>void;
  } = $props();
  type Row = RightsReport["items"][number];
  const kinds = {ambiguous:"Ambiguo", exact:"Un solo riscontro", unmatched:"Senza riscontro ARASAAC"};
  const states = {pending:"Da esaminare", blocked:"Blocco motivato", documented:"Fonte documentata"};
  const fields: [keyof AssetEvidence,string][] = [
    ["author","Autore"],["holder","Titolare"],["source","URL dell’opera"],
    ["license","Licenza"],["license_url","URL della licenza"],
    ["constraints","Vincoli"],["modifications","Modifiche apportate"]
  ];
  const empty = ():AssetEvidence => ({author:"",holder:"",source:"",license:"",license_url:"",constraints:"",modifications:""});
  let documentId=$state("");
  let query=$state("");
  let filter=$state("");
  let limit=$state(15);
  let selected=$state.raw<Row|null>(null);
  let note=$state("");
  let documentSource=$state(false);
  let evidence=$state(empty());
  const rows=$derived(report.items.filter(r=>
    (!documentId || r.document_id===documentId) &&
    (!filter || r.kind===filter || r.status===filter) &&
    [title(r.document_id),r.document_id,r.asset,r.sha256,...r.candidates].join(" ").toLowerCase().includes(query.trim().toLowerCase())));
  function choose(row:Row|null){
    reset();
    selected=row;
    note=row?.record?.note??"";
    documentSource=!!row?.record?.evidence;
    evidence={...(row?.record?.evidence??empty())};
  }
  function clear(){limit=15;choose(null)}
  function review(){
    if(!selected)return;
    const {document_id,asset,sha256}=selected;
    propose({op:"review_asset",record:{document_id,asset,sha256,note:note.trim(),evidence:documentSource?evidence:null}});
  }
</script>

<section aria-label="Diritti degli allegati">
  <h4>Allegati del pacchetto</h4>
  <p>{report.items.length} occorrenze · {report.unique} file distinti · {report.documents.length} materiali</p>
  <p>File ARASAAC confrontati in locale · {report.catalog}</p>
  {#if !report.catalog || report.missing}
    <p role="status">Confronto incompleto. {report.missing ? report.missing+" voci non disponibili." : "Catalogo locale assente o vuoto."}</p>
  {/if}
  {#if report.stale}<p role="status">{report.stale} revisioni precedenti non corrispondono più agli allegati attivi.</p>{/if}
  <p>La corrispondenza dei file aiuta a cercare la fonte. La distribuzione resta sospesa anche dopo averla documentata.</p>
  <label>Materiale
    <select bind:value={documentId} onchange={clear}>
      <option value="">Tutti i materiali</option>
      {#each report.documents as doc}<option value={doc.id}>{title(doc.id)} ({doc.count})</option>{/each}
    </select>
  </label>
  <label>Riscontro o stato
    <select bind:value={filter} onchange={clear}>
      <option value="">Tutti gli allegati</option>
      {#each Object.entries({...kinds,...states}) as [key,value]}
        <option value={key}>{value} ({report.counts[key]??0})</option>
      {/each}
    </select>
  </label>
  <label>Cerca titolo, file, ID o impronta<input type="search" bind:value={query} oninput={clear}/></label>
  <p role="status">{rows.length} risultati</p>
  {#if selected}
    <button onclick={()=>choose(null)}>Torna ai risultati</button>
    <h4>{title(selected.document_id)}</h4>
    <p>{selected.asset} · {states[selected.status]}</p>
    <p>SHA-256 · <code>{selected.sha256}</code></p>
    <p>{kinds[selected.kind]} · {selected.names.join(" · ")}</p>
    {#if selected.core_hint}<p>Core · {selected.core_hint==="identical"?"file identico":"coincide solo ignorando gli spazi esterni"}</p>{/if}
    {#each selected.candidates as n}
      <p>Riferimento locale ARASAAC · {n}<br/><code>https://arasaac.org/pictograms/{n}</code></p>
    {/each}
    <label>Decisione
      <select bind:value={documentSource}>
        <option value={false}>Blocca e annota il motivo</option>
        <option value={true}>Documenta la fonte</option>
      </select>
    </label>
    {#if documentSource}
      {#each fields as [key,label]}
        <label>{label}<input bind:value={evidence[key]} /></label>
      {/each}
    {/if}
    <label>Motivazione e riscontri<textarea rows="3" bind:value={note}></textarea></label>
    <button disabled={!note.trim() || (documentSource && fields.some(([key])=>!evidence[key].trim()))}
      onclick={review}>Rivedi decisione</button>
  {:else}
    <div class="list">
      {#each rows.slice(0,limit) as row}
        <button onclick={()=>choose(row)}>
          <strong>{title(row.document_id)}</strong>
          <span>{row.asset.split("/").pop()}</span>
          <span>{kinds[row.kind]} · {states[row.status]}</span>
        </button>
      {/each}
    </div>
    {#if rows.length>limit}<button onclick={()=>limit+=15}>Mostra altri</button>{/if}
  {/if}
</section>
<style>
  section{margin:8px 0 18px;overflow-wrap:anywhere;min-width:0}
  h4{margin:12px 0 6px}
  p{font-size:14px;margin:6px 0 10px}
  label,.list,.list button{display:grid;grid-template-columns:minmax(0,1fr);gap:5px;margin:8px 0}
  select,input,textarea,button{box-sizing:border-box;font:inherit;min-width:0;max-width:100%;padding:9px;border:1px solid #879fac;border-radius:8px;color:#143947;background:white}
  button{cursor:pointer;min-height:44px}
  button:disabled{opacity:.55;cursor:default}
  .list{max-height:22rem;overflow:auto;padding:3px}
  .list button{margin:0;text-align:left;background:#f3f8fa;min-height:auto;overflow-wrap:anywhere}
  .list button:hover,.list button:focus-visible{background:#dff4ee}
  span{font-size:.875rem}
</style>
