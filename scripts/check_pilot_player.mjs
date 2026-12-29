// Prova il riduttore del lettore sui dati delle copie, senza UI o sintesi.
import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {createRequire} from "node:module";
const ts=createRequire(import.meta.url)(process.argv[2]||"typescript");
const source=readFileSync(new URL("../src/lib/universal/player.ts",import.meta.url),"utf8");
const {play}=await import("data:text/javascript;base64,"+Buffer.from(ts.transpileModule(source,
  {compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText).toString("base64"));
const docs=JSON.parse(readFileSync(0,"utf8"));
const initial=(index=0)=>({index,history:[],message:[],feedback:null,toggled:[]});
const run=(d,s,e)=>play(d,s,e,e.id);
const get=(p,id)=>p.elements.find(e=>e.id===id);
const report=[];
for(const [i,d] of docs.entries()){
  const {pages}=d;
  const graph=pages.map(()=>new Set());
  let actions=0;
  let spoken=0;
  for(const [j,p] of pages.entries()){
    for(const e of p.elements){
      const type=e.action?.type;
      if(!type)continue;
      const prev=initial(j);
      if(type==="back")prev.history=[0];
      const next=run(d,prev,e);
      assert.equal(next.notice,"",e.id);
      if(type==="navigate"||type==="home"||type==="back"){
        const target=type==="navigate"?pages.findIndex(item=>item.id===e.action.target_page):0;
        assert.equal(next.index,target,e.id);
        graph[j].add(target); actions++;
      }
      if(type==="speak"){assert.ok(next.speech.trim(),e.id);spoken++;}
    }
  }
  if([0,1,2,4,6,7].includes(i)){
    for(let n=0;n<pages.length;n++){
      const reached=new Set([n]);
      for(const src of reached) for(const dest of graph[src])reached.add(dest);
      assert.equal(reached.size,pages.length,d.title);
    }
  }
  const p=pages[0];
  if(i===2){
    let s=initial();
    const before=JSON.stringify(d);
    const step=n=>{s=run(d,s,get(pages[s.index],"controllo-"+n));};
    const turn=()=>{s=run(d,s,get(pages[s.index],"cambia"));};
    for(let n=1;n<=4;n++)step(n);
    turn();
    assert.deepEqual(s.toggled,[]);
    for(let n=5;n<=7;n++)step(n);
    turn();
    assert.deepEqual(s.toggled,[1,2,3,4].map(n=>"controllo-"+n));
    step(2);
    assert.deepEqual(s.toggled,["controllo-1","controllo-3","controllo-4"]);
    assert.ok(s.speech.startsWith("Spunta rimossa"));
    turn();
    assert.deepEqual(s.toggled,[5,6,7].map(n=>"controllo-"+n));
    assert.equal(JSON.stringify(d),before);
  }
  if(i===3){
    let s=initial();
    for(let n=0;n<5;n++) s=run(d,s,get(p,"token-"+n));
    assert.equal(s.toggled.length,5);
    assert.deepEqual(initial().toggled,[]);
  }
  if(i===4||i===5){
    const j=i===4?1:0;
    if(i===5) {
      const winners=p.elements.filter(e=>e.id.includes("-choice-") && e.metadata.correct);
      assert.equal(new Set(winners.map(e=>e.x_mm)).size,3);
    }
    for(let n=0;n<(i===4?5:6);n++){
      const options=pages[j].elements.filter(e=>e.id.startsWith(i===4?'q-'+n+'-opt-':'item-'+n+'-choice-'));
      assert.equal(options.filter(e=>e.metadata.correct).length,1);
      const animal=["casa","acqua","nido","deserto","ghiaccio"];
      const image=get(p,'item-'+n+'-img')?.text;
      for(const option of options){
        const expected=i===4 ? option.text.endsWith(animal[n]) :
          get(p,"item-"+n+"-word").text.replace("___",option.text).toLowerCase()===image.toLowerCase();
        assert.equal(run(d,initial(j),option).feedback.ok,expected,option.id);
      }
    }
  }
  if(i===8){
    let s=initial();
    for(const suffix of ["todo","doing","done","todo"]){
      for(let n=0;n<5;n++)s=run(d,s,get(p,"step-"+n+"-"+suffix));
      assert.equal(s.toggled.length,5);
      assert.ok(s.toggled.every(k=>k.endsWith(suffix)));
    }
  }
  report.push({id:d.id,actions,spoken});
}
console.log(JSON.stringify(report));
