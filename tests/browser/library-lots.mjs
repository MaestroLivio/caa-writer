import {createRequire} from "node:module";
import {join} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {existsSync} from "node:fs";
import assert from "node:assert/strict";
const {chromium}=createRequire(import.meta.url)(process.argv[2]||"playwright-core");
const browser=await chromium.launch();
try{
 const page=await browser.newPage({viewport:{width:1366,height:900}});
 const errors=[];
 page.on("pageerror",e=>errors.push(e.message));
 page.on("request",r=>{if(!r.url().startsWith("file:"))errors.push(r.url().slice(0,30))});
 page.setDefaultTimeout(5000);
 await page.goto(pathToFileURL(join(process.argv[3],"Confronto.html")).href);
 assert.equal(await page.locator("nav button").count(),340);
 const packs=await page.locator("#pack option").evaluateAll(nodes=>nodes.slice(1).map(n=>n.value));
 assert.equal(packs.length,9);
 let count=0;
 for(const pack of packs){
   await page.selectOption("#pack",pack);
   count+=await page.locator("nav button").count();
   if(pack==="stampabili")await page.locator("nav button").nth(1).press("Enter");
   if(await page.isEnabled("#next"))await page.locator("#next").press("Enter");
   await page.evaluate(()=>Promise.all(Array.from(document.querySelectorAll(".sheets img"),img=>img.decode())));
   for(const url of await page.locator("a:visible").evaluateAll(nodes=>nodes.map(n=>n.href)))assert.ok(existsSync(fileURLToPath(url)));
   if(process.argv[4])await page.locator("#right").screenshot({path:join(process.argv[4],"sample-"+pack+".png")});
 }
 assert.equal(count,340);
 await page.selectOption("#pack","");
 await page.selectOption("#filter","symbols");
 assert.equal(await page.locator("nav button").count(),await page.evaluate(()=>cards.filter(c=>c.issues.length).length));
 await page.locator("#exceptions summary").click();
 await page.evaluate(()=>Promise.all(Array.from(document.querySelectorAll(".options img"),img=>{img.loading="eager";return img.decode()})));
 await page.selectOption("#filter","actions");
 await page.fill("#query","zzzzzzzz");
 assert.equal(await page.locator("#card").isVisible(),false);
 await page.selectOption("#filter","");
 await page.fill("#query","zaino");
 assert.ok(await page.locator("nav button").count());
 await page.fill("#query","");
 await page.setViewportSize({width:320,height:680});
 await page.check("#gray");
 for(const pack of packs){
   await page.selectOption("#pack",pack);
   await page.selectOption("#pick",{index:1});
   await page.evaluate(()=>Promise.all(Array.from(document.querySelectorAll(".sheets img"),img=>img.decode())));
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,pack);
 }
 assert.deepEqual(errors,[]);
 console.log("OK · 340 proposte · 9 pacchetti · tastiera, filtri, 320 px e scala di grigi");
} finally{await browser.close()}
