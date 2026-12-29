// Prove UI sul componente vero in modalità web offline e sulle copie dell’editor.
import {createServer} from "vite";
import {createRequire} from "node:module";
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const {chromium}=createRequire(import.meta.url)(process.argv[2]||"playwright-core");
const dir=process.argv[3]||".local/Piloti-L10";
const cards=JSON.parse(readFileSync(join(dir,"Risultati.json")));
const server=await createServer({server:{host:"127.0.0.1",port:16597,strictPort:false},logLevel:"error"});
let browser;
try {
  await server.listen();
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1280,height:840}});
  page.setDefaultTimeout(6000);
  const errors=[];
  page.on("pageerror",e=>{errors.push(e.message);console.error(e.message.slice(0,200))});
  const base=server.resolvedUrls.local[0];
  await page.route("**/*",route=>route.request().url().startsWith(base)?route.continue():route.abort());
  await page.goto(new URL("/tests/browser/pilot-editor.html",base).href);
  await page.waitForFunction(()=>!!window.loadPilot);
  let pages=0,empty=0;
  const item=id=>page.locator('[data-editor-id="'+id+'"]');
  for(const [i,c] of cards.entries()){
    const path=join(dir,c.name,"Proposta.caadoc");
    assert.equal(createHash("sha256").update(readFileSync(path)).digest("hex"),c.sha256);
    const doc=JSON.parse(execFileSync("unzip",["-p",path,"document.json"],{maxBuffer:48*1024*1024})).universal;
    await page.evaluate(d=>window.loadPilot(d),doc);
    await page.locator(".thumb").first().waitFor();
    assert.equal(await page.locator(".thumb").count(),doc.pages.length);
    for(const [j,p] of doc.pages.entries()){
      await page.locator(".thumb").nth(j).press("Enter");
      assert.equal(await page.locator(".ueditor__margin-handle").count(),0);
      const layer=page.locator(".ueditor__page .uel");
      assert.equal(await layer.count(),p.elements.filter(e=>e.visible).length,c.name);
      empty+=await page.locator('.uel[role=button]').evaluateAll(nodes=>nodes.filter(n=>!n.getAttribute("aria-label")&&!n.textContent.trim()).length);
      pages++;
    }
    await page.locator(".thumb").first().press("Enter");
    if(i===3){
      for(let n=0;n<5;n++){
        const token=page.getByRole("button",{name:"Gettone "+(n+1)+" di 5",exact:true});
        await token.press("Enter");
        assert.equal(await token.getAttribute("aria-pressed"),"true");
      }
      assert.equal(await page.evaluate(()=>speech.length),5);
    }
    if(i===2){
      await item("lib_seq_zaino_verticale-p1-title").click();
      assert.equal(await page.locator(".ueditor__chip").count(),0);
      await item("controllo-1").press("Space");
      assert.equal(await item("controllo-1").getAttribute("aria-pressed"),"true");
      await item("cambia").press("Enter");
      await item("controllo-5").waitFor();
      await page.locator(".ueditor__stage:focus").waitFor();
      assert.match(await page.locator(".ueditor__stage").getAttribute("aria-label"),/^Pagina 2 di 2/);
      await page.keyboard.press("Tab");
      assert.ok(await page.locator(".uel:focus").count());
      assert.equal(await page.evaluate(()=>speech.length),1);
      await item("controllo-5").press("Space");
      await item("cambia").press("Enter");
      assert.equal(await item("controllo-1").getAttribute("aria-pressed"),"true");
      const reset=page.getByRole("button",{name:"Azzera scelte (2)"});
      page.once("dialog",d=>d.dismiss());
      await reset.press("Enter");
      page.once("dialog",d=>d.accept());
      await reset.press("Enter");
      assert.equal(await item("controllo-1").getAttribute("aria-pressed"),"false");
    }
  }
  console.log({pages,empty});
  assert.equal(pages,42);
  assert.equal(empty,0);
  assert.deepEqual(errors,[]);
} finally {await browser?.close();await server.close()}
