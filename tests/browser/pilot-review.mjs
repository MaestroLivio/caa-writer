import {createRequire} from "node:module";
import {pathToFileURL,fileURLToPath} from "node:url";
import {existsSync,readFileSync} from "node:fs";
import assert from "node:assert/strict";
const {chromium}=createRequire(import.meta.url)(process.argv[2]||"playwright-core");
const browser=await chromium.launch();
try {
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("request",r=>{if(!r.url().startsWith("file:"))errors.push(r.url())});
  page.setDefaultTimeout(5000);
  await page.goto(pathToFileURL(process.argv[3]).href);
  assert.equal(await page.locator("nav button").count(),10);
  let total=0;
  for(let i=0;i<10;i++){
    await page.locator("nav button").nth(i).click();
    for(const url of await page.locator("a:visible").evaluateAll(anchors=>anchors.map(a=>a.href))){
      assert.ok(existsSync(fileURLToPath(url)),url);
    }
    do {
      await page.evaluate(()=>Promise.all(Array.from(document.images,img=>img.decode())));
      total++;
      if(await page.locator("#next").isDisabled())break;
      await page.locator("#next").click();
    }while(total<50);
  }
  assert.equal(total,42);
  await page.setViewportSize({width:375,height:720});
  await page.locator("#gray").check();
  await page.locator(".sheets.gray").waitFor();
  for(let i=0;i<10;i++){
    await page.locator("#choose").selectOption(String(i));
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  }
  await page.setViewportSize({width:320,height:720});
  await page.locator("#choose").selectOption("2");
  await page.locator("summary").press("Enter");
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  for(const [name,value] of Object.entries({role:"Redazione",access:"Tastiera",version:"Proposta",
      outcome:"Interrotto",issue:"Disorientamento"})){
    await page.locator('[name="'+name+'"]').selectOption(value);
  }
  await page.locator("textarea").fill("Test <img> senza dati personali");
  page.once("dialog",dialog=>dialog.dismiss());
  await page.locator("#next").click();
  assert.equal(await page.locator("#pages").inputValue(),"0");
  await page.locator("#record").press("Enter");
  await page.getByText(/STOP su 1 prova/).first().waitFor();
  assert.equal(await page.locator("#observations img").count(),0);
  const download=page.waitForEvent("download");
  await page.locator("#download").click();
  const {trials}=JSON.parse(readFileSync(await (await download).path(),"utf8"));
  assert.equal(trials.length,1);
  assert.equal(trials[0].id,"lib_seq_zaino_verticale");
  assert.equal(trials[0].page,1);
  assert.match(trials[0].sha256,/^[a-f0-9]{64}$/);
  page.once("dialog",dialog=>dialog.accept());
  await page.getByRole("button",{name:"Rimuovi prova 1"}).click();
  assert.equal(await page.locator("#observations li").count(),0);
  assert.deepEqual(errors,[]);
  console.log("OK · 10 materiali · 42 confronti · 84 anteprime · 320 e 375 px · registro, blocco ed esportazione · offline");
}finally{await browser.close()}
