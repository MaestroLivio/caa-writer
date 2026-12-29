// Test del componente con le prime quattro anteprime CLI e paginazione sintetica.
import {createServer} from "vite";
import {createRequire} from "node:module";
import {execFileSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import assert from "node:assert/strict";
const {chromium}=createRequire(import.meta.url)(process.argv[2] ?? "playwright-core");
const dir=mkdtempSync(join(tmpdir(),"caa-ui-"));
const server=await createServer({server:{host:"127.0.0.1",port:16596,strictPort:false},logLevel:"error"});
let browser;
try {
  const data=JSON.parse(execFileSync(resolve("src-tauri/target/debug/caa-cli"),
    ["--access","read","--resources",resolve("resources"),"--data-dir",dir,
     "call","library.search",JSON.stringify({query:"preparare lo zaino",limit:4})],{maxBuffer:24e6}));
  await server.listen();
  browser=await chromium.launch();
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.setDefaultTimeout(5000);
  await page.exposeFunction("catalog",()=>data);
  await page.goto(new URL("/tests/browser/library-activity.html",server.resolvedUrls.local[0]).href);
  const click=name=>page.getByRole("button",{name,exact:true}).first().click();
  const input=page.getByRole("searchbox");
  const checkWidth=async()=>assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await input.fill("preparare lo zaino");
  await input.press("Enter");
  await click("Stampabile");
  await page.getByText("Confronta le prime due").waitFor();
  for(const width of [1280,768,320]){
    await page.setViewportSize({width,height:820});
    await checkWidth();
    await click("Confronta le prime due");
    await page.getByText("Confronta i materiali").waitFor();
    await page.waitForFunction(()=>[...document.querySelectorAll("dialog img")].filter(i=>i.naturalWidth).length===2);
    assert.equal(await page.locator("dialog").evaluate(el=>el.scrollWidth<=el.clientWidth),true);
    if(process.env.CAA_UI_CAPTURE)await page.screenshot({path:join(process.env.CAA_UI_CAPTURE,"compare-"+width+".png")});
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({state:"detached"});
    await click("Apri scheda");
    await page.getByText("Materiali correlati").waitFor();
    await click("Esplora il pacchetto");
    await page.getByText("Nel pacchetto").waitFor();
    await click("‹ Scheda");
    await click("Confronta");
    await click("‹ Risultati");
  }
  await input.fill("nessuno");await input.press("Enter");
  await click("Rimuovi Stampabile");
  assert.equal(await input.inputValue(),"nessuno");
  await click("Cancella ricerca");
  await click("Successivi ›");
  await page.locator("#sheet-test25").click();
  await page.locator("dialog").getByRole("button",{name:"Usa",exact:true}).click();
  await page.waitForFunction(()=>document.activeElement?.id==="sheet-test25");
  assert.equal(await page.evaluate(()=>opened.readOnly),true);
  assert.deepEqual(errors,[]);
  console.log("OK 1280/768/320, immagini reali, confronto, correlati, filtro, seconda pagina e focus");
} finally { await browser?.close(); await server.close(); rmSync(dir,{recursive:true,force:true}); }
