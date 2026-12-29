// Verifica su file chiusi. I byte dei materiali vengono soltanto letti.
import {createRequire} from "node:module";
import {createHash} from "node:crypto";
import {readFileSync,readdirSync} from "node:fs";
import {execFileSync} from "node:child_process";
import {join} from "node:path";
import assert from "node:assert/strict";
const require=createRequire(import.meta.url);
const ts=require(process.argv[2]||"typescript");
const {chromium}=require(process.argv[3]||"playwright-core");
const root=process.argv[4]||".local/Lotti-L11";
const code=readFileSync(new URL("../src/lib/universal/player.ts",import.meta.url),"utf8");
const {play}=await import("data:text/javascript;base64,"+Buffer.from(ts.transpileModule(code,
 {compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText).toString("base64"));
const browser=await chromium.launch();
const sha=file=>createHash("sha256").update(readFileSync(file)).digest("hex");
try {
 const page=await browser.newPage();
 await page.route("**/*",route=>route.abort());
 for(const dir of readdirSync(root).sort().filter(d=>/^\d\d-/.test(d))){
   if(Number(dir.slice(0,2))<Number(process.argv[5]||1)||Number(dir.slice(0,2))>Number(process.argv[6]||70))continue;
   const log=JSON.parse(readFileSync(join(root,dir,"Lotto.json")));
   for(const [i,c] of log.items.entries()){
     const folder=join(root,c.folder);
     const file=join(folder,"Proposta.caadoc");
     assert.equal(sha(file),c.sha256);
     assert.equal(sha(join(folder,"Prima.caadoc")),c.original);
     const doc=JSON.parse(execFileSync("unzip",["-p",file,"document.json"],{maxBuffer:48*1024*1024})).universal;
     assert.equal(doc.id,c.id);
     const ops=log.change.edits[i].commands;
     const test={id:c.id,sha256:c.sha256,actions:0,pixels:[]};
     for(const [j,p] of doc.pages.entries()){
       const controls=ops.filter(o=>o.page===p.id&&(o.op==="add_element"||o.op==="set_action"));
       for(const op of controls){
         const e=p.elements.find(e=>e.id===(op.id??op.element.id));
         const state={index:j,history:[],toggled:[],message:[],feedback:null};
         const next=play(doc,state,e,e.id);
         assert.equal(next.notice,"",c.id);
         switch(e.action.type){
           case "toggle":
             assert.deepEqual(next.toggled,[e.id]);
             if(e.metadata.checklist)assert.deepEqual(play(doc,next,e,e.id).toggled,[]);
             if(typeof e.metadata.correct==="boolean")assert.equal(next.feedback.ok,e.metadata.correct);
             break;
           case "speak": assert.ok(next.speech.trim(),c.id);break;
           case "navigate":
             assert.equal(next.index,e.id==="l11-avanti"?(j+1)%doc.pages.length:j-1);
             break;
           default:throw Error(e.action.type);
         }
         test.actions++;
       }
       const svgs=["a","b"].map(side=>readFileSync(join(folder,side+j+".svg")).toString("base64"));
       const diff=await page.evaluate(async data=>{
         const imgs=await Promise.all(data.map(async s=>{
           const img=new Image();
           img.src="data:image/svg+xml;base64,"+s;
           await img.decode();
           return img;
         }));
         const canvas=document.createElement("canvas");
         canvas.width=imgs[0].naturalWidth;
         canvas.height=imgs[0].naturalHeight;
         const ctx=canvas.getContext("2d",{willReadFrequently:true});
         const [a,b]=imgs.map(img=>{
           if(img.naturalWidth!==canvas.width||img.naturalHeight!==canvas.height)throw Error("Formato diverso");
           ctx.drawImage(img,0,0);
           return new Uint32Array(ctx.getImageData(0,0,canvas.width,canvas.height).data.buffer);
         });
         let count=0;
         for(let k=0;k<a.length;k++)if(a[k]!==b[k])count++;
         return count;
       },svgs);
       test.pixels.push(diff);
     }
     console.log(JSON.stringify(test));
   }
 }
}finally{await browser.close()}
