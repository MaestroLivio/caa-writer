import {createServer} from "vite";
import {createRequire} from "node:module";
import assert from "node:assert/strict";
// Da radice: node tests/browser/symbol-review.mjs [percorso assoluto di playwright-core]
const {chromium}=createRequire(import.meta.url)(process.argv[2] ?? "playwright-core");
const server=await createServer({server:{host:"127.0.0.1",port:16597,strictPort:false},logLevel:"error"});
let browser;
try{
 await server.listen();
 browser=await chromium.launch();
 const page=await browser.newPage({viewport:{width:320,height:780}});
 page.setDefaultTimeout(5000);
 page.on("pageerror",e=>console.error(e.message));
 await page.goto(new URL("/tests/browser/symbol-review.html",server.resolvedUrls.local[0]).href);
 const click=name=>page.getByRole("button",{name}).click();
 const input=page.getByRole("textbox");
 await click("Usa testo");await click(/Esercizio/);
 await page.getByText("Voce mantenuta · i miei compiti").waitFor();
 assert.equal(await page.evaluate(()=>document.querySelector(".review").scrollWidth<=document.querySelector(".review").clientWidth),true);
 await click("Annulla");assert.deepEqual(await page.evaluate(()=>applied),[]);
 await click(/Esercizio/);await click("Applica");assert.deepEqual(await page.evaluate(()=>applied),["sample.1"]);
 await input.fill("none");await input.press("Enter");await page.getByText(/Nessun risultato locale/).waitFor();
 await input.fill("slow");await input.press("Enter");await page.evaluate(()=>show(false));await page.waitForTimeout(500);
 assert.equal(await page.locator(".elem-symbol").count(),0);
 await page.evaluate(()=>show(true));await page.getByText(/Elemento bloccato/).waitFor();
 assert.deepEqual(await page.evaluate(()=>calls),["search_symbols","search_symbols","search_symbols"]);
 console.log("OK confronto, annulla, applica, assenza offline, cambio selezione, blocco e larghezza 260px");
}finally{await browser?.close();await server.close()}
