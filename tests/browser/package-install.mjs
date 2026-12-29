// Prova del pannello isolato con risposte Tauri simulate.
import {createServer} from "vite";
import {createRequire} from "node:module";
import assert from "node:assert/strict";
const {chromium}=createRequire(import.meta.url)(process.argv[2] ?? "playwright-core");
const server=await createServer({server:{host:"127.0.0.1",port:16596,strictPort:false},logLevel:"error"});
let browser;
try {
  await server.listen();
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:320,height:820}});
  page.setDefaultTimeout(5000);
  page.on("pageerror",error=>console.error(error.message));
  await page.goto(new URL("/tests/browser/package-install.html",server.resolvedUrls.local[0]).href);
  const click=name=>page.getByRole("button",{name,exact:true}).click();
  await click("Copia Tavole nel profilo");
  await click("Annulla ultima installazione");
  await click("Mantieni versione");
  assert.deepEqual(await page.evaluate(()=>calls),[["library_package_update",{id:"aac",source:"inclusa",confirm:true}]]);
  await click("Annulla ultima installazione");
  assert.ok(await page.locator(".restore").evaluate(el=>el.scrollWidth<=el.clientWidth));
  await page.getByRole("button",{name:"Conferma ripristino"}).press("Enter");
  await page.getByText(/Ripristinato il catalogo/).waitFor();
  assert.deepEqual(await page.evaluate(()=>calls.at(-1)),["library_packages_rollback",{revision:"r1",confirm:true}]);
  await page.getByRole("button",{name:"Copia Tavole nel profilo"}).waitFor();
  console.log("OK · 320px, copia offline, annullamento, conferma da tastiera e aggiornamento stato");
} finally {
  await browser?.close();
  await server.close();
}
