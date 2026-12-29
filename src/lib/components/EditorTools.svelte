<script lang="ts">
  import { play, playable, playLabel, readingSequence, type PlayState } from "../universal/player";
  import { api } from "../api";
  import type { UniversalDocument, UniversalCommand, RenderedDocument, RenderedElement, RenderedGridCell } from "../types";

  let { doc, rendered, localRender, pageIndex, ids, busy, onSpeak, commit }: {
    localRender: (document:UniversalDocument)=>RenderedDocument; doc: UniversalDocument; rendered: RenderedDocument; pageIndex: number; ids: string[];
    busy: boolean; onSpeak: (text: string) => void; commit: (ops: UniversalCommand[]) => void;
  } = $props();

  const presets = [
    ["heading","Titolo","#164265","#fff"],["card","Carta","#F1F8FF","#142E43"],
    ["step","Passo","#E1F7EE","#123D36"],["pair","Coppia","#F5EFFF","#3E275E"],
    ["token","Gettone","#FFF2CA","#512F06"],["contrast","Alto contrasto","#000","#fff"],
    ["print","Stampa","#fff","#000"]
  ];
  let panel: HTMLDialogElement;
  let inserting = $state(false);
  let name = $state("");
  let second = $state("");
  let useSymbol = $state(false);
  let x = $state(15);
  let y = $state(15);
  const dimensions = ["120 × 18", "48 × 48", "80 × 22", "100 × 42", "28 × 28"];
  let trial = $state(false);
  let index = $state(0);
  let order = $state(0);
  let guide = $state("");
  let cut = $state(false);
  let preset = $state("");
  let scope = $state("one");
  let voice = $state(false);
  let message = $state<PlayState["message"]>([]);
  let marks = $state<Record<number, string[]>>({});
  const toggled = $derived(marks[index] ?? []);
  const phrase = $derived(message.map(m=>m.text));
  let trail = $state<number[]>([]);
  let info = $state("");
  let preview = $state<{before:string; after:string; key:string; warnings:string[]; mismatches:string[]}>();
  let loading = $state(false);
  let request = 0;
  const page = $derived(doc.pages[pageIndex]);
  const selected = $derived(page?.elements.find(e=>e.id===ids[0]));
  const targets = $derived(page?.elements.filter(e=>!e.locked && e.visible && (scope==="one" ? e.id===ids[0] :
    scope==="selection" ? ids.includes(e.id) : e.kind===selected?.kind)) ?? []);
  const ops = $derived.by(()=>{
    const list:UniversalCommand[]=[];
    if(inserting){
      if(!name.trim() || (preset==="pair" && !second.trim()) || !Number.isFinite(x) || !Number.isFinite(y)) return list;
      let n=1;
      while(page.elements.some(e=>e.id===preset+"-"+n)) n++;
      return [{op:"insert_component",page:page.id,id:preset+"-"+n,preset,text:name.trim(),
        ...(preset==="pair"?{second:second.trim()}:{}),
        ...(preset==="card" && useSymbol?{symbol_from:selected?.id}:{}),x_mm:x,y_mm:y}];
    }
    if(!selected || selected.locked) return list;
    const base={page:page.id,id:selected.id};
    const m=selected.metadata as Record<string,unknown> | null;
    if(preset) for(const e of targets) list.push({...base,op:"apply_component",id:e.id,preset});
    if(order!==(m?.reading_order??0)) list.push({...base,op:"set_reading_order",order});
    if(guide!==(m?.guide_step??"")) list.push({...base,op:"set_guide_step",step:guide});
    if(cut!==!!m?.cut_zone) list.push({...base,op:"set_cut_zone",enabled:cut});
    return list;
  });
  const current = $derived(rendered.pages[index]);
  const items = $derived.by(()=>{
    const entries: {item:RenderedElement|RenderedGridCell; key:string; label:string; hint:string; cut:boolean}[]=[];
    for(const e of readingSequence((current?.elements??[]).filter(e=>e.visible))){
      for(const item of e.cells?.length ? e.cells.filter(c=>!c.hidden) : [e]){
        const label=playLabel(item);
        if(!label&&!item.action&&!item.symbol_id&&!item.image_asset&&!item.svg) continue;
        entries.push({item,key:item===e?e.id:e.id+"/"+item.id,label,hint:String(e.metadata?.guide_step??""),cut:!!e.metadata?.cut_zone});
      }
    }
    return entries;
  });
  function reset(){
    index=pageIndex; message=[]; marks={}; trail=[]; info=""; voice=false; preview=undefined; request++; loading=false;
  }
  function open(play:boolean, create=false){
    reset(); trial=play; inserting=create; preset=create?"card":""; scope="one";
    name=""; second=""; useSymbol=false;
    x=y=Math.max(15,doc.page?.margin_mm??0);
    const m=selected?.metadata as Record<string,unknown>|null;
    guide=String(m?.guide_step??""); order=Number(m?.reading_order)||0; cut=!!m?.cut_zone;
    panel.showModal();
  }
  function activate(item:RenderedElement|RenderedGridCell,key:string){
    const next=play(rendered,{index,history:trail,message,toggled,marks,feedback:null},item,key);
    index=next.index;
    trail=next.history;
    message=next.message;
    marks=next.marks ?? {};
    info=next.notice||next.feedback?.text||next.speech;
    if(voice&&next.speech) onSpeak(next.speech);
  }
  function browse(to:number){
    trail=[...trail,index]; index=to; info="";
  }
  function checkRects(native:RenderedDocument,local:RenderedDocument){
    const mismatches:string[]=[];
    const page=local.pages[pageIndex];
    const fields=["x_mm","y_mm","w_mm","h_mm"] as const;
    function inspect(a:RenderedElement|RenderedGridCell,b?:RenderedElement|RenderedGridCell){
      if(!b || fields.some(k=>!Number.isFinite(b[k])||Math.abs(a[k]-b[k])>0.5)) mismatches.push(a.id);
    }
    for(const el of native.pages[pageIndex].elements){
      if(!el.visible) continue;
      const match=page?.elements.find(e=>e.id===el.id);
      inspect(el,match);
      for(const cell of el.cells??[]) if(!cell.hidden) inspect(cell,match?.cells?.find(c=>c.id===cell.id));
    }
    return mismatches;
  }
  function contrast(fg?:string,bg?:string){
    function luminance(hex:string){
      const [r,g,b]=[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255)
        .map(v=>v<=0.04045?v/12.92:((v+0.055)/1.055)**2.4);
      return 0.2126*r+0.7152*g+0.0722*b;
    }
    if(!fg||!bg||![fg,bg].every(v=>/^#[0-9a-f]{6}$/i.test(v))) return null;
    const a=luminance(fg),b=luminance(bg);
    return (Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
  }
  async function compare(){
    const n=++request;
    const key=JSON.stringify([doc,ops]);
    const snapshot=JSON.parse(key);
    loading=true; preview=undefined; info="";
    try{
      const result=await api.documentApply(snapshot[0],snapshot[1]);
      const before=(await api.documentPageSvgs(snapshot[0]))[pageIndex];
      const after=(await api.documentPageSvgs(result.document))[pageIndex];
      if(!before||!after) throw Error("Anteprima incompleta");
      if(n===request) preview={before,after,key,warnings:result.rendered?.warnings??[],mismatches:checkRects(result.rendered,localRender(result.document))};
    }catch(error){if(n===request) info=String(error)}
    finally{if(n===request) loading=false}
  }
</script>

<div class="tools">
  <button class="btn" disabled={busy||!page} onclick={()=>open(false,true)}>Inserisci componente</button>
  <button class="btn" disabled={busy||!selected||selected.locked} onclick={()=>open(false)}>Aspetto e guida</button>
  <button class="btn" disabled={busy} onclick={()=>open(true)}>Prova utilizzatore</button>
</div>
<dialog bind:this={panel} aria-labelledby="tools-title" onclose={reset} onkeydown={e=>e.stopPropagation()}>
  <header><h2 id="tools-title">{trial?"Prova utilizzatore":inserting?"Inserisci componente":"Aspetto e guida"}</h2>
    <button class="btn" onclick={()=>panel.close()}>Chiudi</button></header>
  {#if trial}
    <p>Sequenza di lettura · Pagina {index+1} di {rendered.pages.length} · Nessun salvataggio</p>
    <div class="tools">
      <button class="btn" disabled={!index} onclick={()=>browse(index-1)}>Precedente</button>
      <button class="btn" disabled={index>=rendered.pages.length-1} onclick={()=>browse(index+1)}>Successiva</button>
      <button class="btn" onclick={reset}>Ricomincia</button>
      <label><input type="checkbox" bind:checked={voice}/> Usa voce</label>
    </div>
    <p role="status">{phrase.join(" ")||"Scegli una voce per provare l’attività."}</p>
    {#if voice}<button class="btn" disabled={!phrase.length} onclick={()=>onSpeak(phrase.join(" "))}>Leggi frase</button>{/if}
    <div class="tiles">
      {#each items as entry,i}
        {@const ratio=contrast(entry.item.style?.color,entry.item.style?.background)}
        <button disabled={!playable(entry.item)} class:cut={entry.cut} aria-pressed={entry.item.action?.type==="toggle"?toggled.includes(entry.key):undefined} onclick={()=>activate(entry.item,entry.key)}>
          {#if entry.item.svg}
            <img class="pic" alt="" src={"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(entry.item.svg)}/>
          {:else if entry.item.image_asset?.startsWith("data:image/")}
            <img class="pic" alt="" src={entry.item.image_asset}/>
          {/if}
          {toggled.includes(entry.key)?"✓ ":""}{i+1} · {entry.label||"Etichetta mancante"}
          {#if ratio!==null && ratio<4.5}<small>Contrasto basso · {ratio.toFixed(2)} a 1</small>{/if}
          {#if entry.hint}<small>{entry.hint}</small>{/if}
          {#if entry.item.w_mm<9||entry.item.h_mm<9}<small>Area inferiore a 9 mm</small>{/if}
          {#if entry.cut}<small>Da ritagliare</small>{/if}
        </button>
      {:else}<p>Nessun contenuto leggibile in questa pagina.</p>{/each}
    </div>
  {:else}
    {#if inserting}
      <p>Pagina {pageIndex+1} · Posizione fissa in millimetri dal bordo superiore sinistro</p>
      <div class="tiles">
        {#each presets.slice(0,5) as p,i}
          <button style:background={p[2]} style:color={p[3]} aria-pressed={preset===p[0]} onclick={()=>preset=p[0]}>
            {p[1]}<small>{dimensions[i]} mm</small>
          </button>
        {/each}
      </div>
      <fieldset><legend>Contenuto e posizione</legend>
        <label>Testo <input bind:value={name}/></label>
        {#if preset==="pair"}<label>Seconda parola <input bind:value={second}/></label>{/if}
        {#if preset==="card" && (selected?.svg || selected?.image_asset)}
          <label><input type="checkbox" bind:checked={useSymbol}/> Riusa il simbolo selezionato</label>
        {/if}
        <label>Da sinistra <input type="number" step="0.5" min="0" bind:value={x}/></label>
        <label>Dall’alto <input type="number" step="0.5" min="0" bind:value={y}/></label>
      </fieldset>
      <p>{preset==="pair"?"Due celle indipendenti con lettura vocale.":preset==="heading"?"Legge il titolo.":preset==="card"?"Aggiunge la parola alla frase.":"Segna la scelta durante la prova."}</p>
    {:else if selected}
    <p>Pagina {pageIndex+1} · {selected.text||selected.id} · {page.layout}</p>
    <div class="tiles">
      {#each presets as p}
        <button style:background={p[2]} style:color={p[3]} aria-pressed={preset===p[0]} onclick={()=>preset=preset===p[0]?"":p[0]}>{p[1]}</button>
      {/each}
    </div>
    <label>Colori e bordi
      <select bind:value={scope}>
        <option value="one">Solo questo elemento</option>
        <option value="selection">Selezione</option>
        <option value="kind">Stesso tipo nella pagina</option>
      </select>
      {targets.length} visibili e modificabili
    </label>
    <fieldset><legend>Guida del solo elemento attivo</legend>
      <label>Ordine di lettura (0 automatico) <input type="number" min="0" max="65535" bind:value={order}/></label>
      <label>Passaggio <input placeholder="Es. Scegli una carta" bind:value={guide}/></label>
      <label><input type="checkbox" bind:checked={cut}/> Stampa contorno tratteggiato e forbici</label>
    </fieldset>
    {/if}
    {#if page.layout==="flow"}<p>Controlla gli ingombri. Il confronto mantiene le pagine attuali.</p>{/if}
    <button class="btn" disabled={busy||loading||!ops.length||(!inserting&&(!Number.isInteger(order)||order<0||order>65535))} onclick={compare}>{loading?"Preparazione…":"Confronta"}</button>
    {#if preview && preview.key===JSON.stringify([doc,ops])}
      <div class="comparison">
        {#each [preview.before,preview.after] as svg,i}
          <div>{i?"Dopo":"Prima"}<img alt={i?"Proposta":"Originale"} src={"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(svg)}/></div>
        {/each}
      </div>
      {#each preview.warnings as warning}<p>{warning}</p>{/each}
      {#if preview.mismatches.length}
        <p role="alert">Controlla la posizione di {preview.mismatches.join(", ")}. Uno o più rettangoli mancano o differiscono di oltre 0,5 mm fra editor e stampa.</p>
      {:else}
        <p>Rettangoli della pagina entro 0,5 mm fra editor e anteprima di stampa.</p>
      {/if}
      <button class="btn btn--solid" disabled={busy||preview.mismatches.length>0} onclick={()=>{commit(ops);panel.close()}}>Applica modifiche</button>
    {/if}
  {/if}
  <p role="status">{info}</p>
</dialog>
<style>
  input[type=number]{width:6rem}
  .tools,header,fieldset{display:flex;align-items:center;gap:.55rem;flex-wrap:wrap}
  .tools{padding:.35rem .7rem}
  header{justify-content:space-between}
  h2{font-size:1.2rem;margin:0}
  dialog{width:min(46rem,94vw);max-height:88vh;overflow:auto;background:var(--bg,#fff);color:var(--text,#142e43);border:0;border-radius:16px;padding:1.2rem}
  dialog::backdrop{background:#112e4566}
  .tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(9rem,100%),1fr));gap:.65rem;margin:1rem 0}
  .tiles button{min-height:3rem;padding:.65rem;border:1px solid currentColor;border-radius:.65rem;overflow-wrap:anywhere;cursor:pointer}
  .tiles button[aria-pressed=true]{outline:3px solid #197360;outline-offset:2px}
  .tiles button.cut{border:2px dashed}
  small,img{display:block}
  fieldset{margin:1rem 0;padding:.85rem;min-width:0;border:1px solid #8494a2;border-radius:10px}
  label,input,select{max-width:100%}
  .comparison{display:grid;grid-template-columns:1fr 1fr;gap:1rem;margin:1rem 0}
  img.pic{height:4rem;margin-bottom:.3rem}
  img{width:100%;height:34vh;object-fit:contain;background:white}
</style>
