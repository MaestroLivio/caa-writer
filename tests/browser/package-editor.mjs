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
  await page.goto(new URL("/tests/browser/package-editor.html",server.resolvedUrls.local[0]).href);
  const click=name=>page.getByRole("button",{name,exact:true}).click();
  await page.locator("summary").click();
  await click("Ordine");
  await click("Sposta giù");
  await click("Rivedi ordine");
  await click("Annulla");
  assert.deepEqual(await page.evaluate(()=>calls.at(-1).request.change.command.order),["b","a"]);
  assert.equal(await page.evaluate(()=>calls.some(c=>c.commit)),false);
  await click("Percorsi");
  await page.getByLabel("ID percorso").fill("routine");
  await page.getByLabel("Nome del percorso").fill("Prima della scuola");
  for (const id of ["a","c"]) {
    await page.getByLabel("Materiale da collegare").selectOption(id);
    await click("Aggiungi in fondo");
  }
  await click("Rivedi percorso");
  assert.equal(await page.evaluate(()=>document.querySelector("details").scrollWidth<=document.querySelector("details").clientWidth),true);
  await click("Conferma nella bozza");
  const calls=await page.evaluate(()=>window.calls);
  assert.deepEqual(calls.at(-1).request.change.command.path.documents,["a","c"]);
  assert.equal(calls.at(-1).request.revision,"prova");
  assert.equal(calls.filter(c=>c.commit).length,1);
  assert.equal(await page.evaluate(()=>before===localStorage.getItem("caa.library.favorites.v2")),true);
  await click("Diritti");
  await page.getByLabel("Riscontro o stato").selectOption("ambiguous");
  await page.getByLabel("Cerca titolo, file, ID o impronta").fill("34");
  await page.getByRole("button",{name:/example.svg/}).click();
  await page.getByText("https://arasaac.org/pictograms/34").waitFor();
  await page.getByLabel("Motivazione e riscontri").fill("Fonti discordanti");
  await click("Rivedi decisione");
  await page.getByText("Blocco · Fonti discordanti").waitFor();
  assert.equal(await page.evaluate(()=>calls.at(-1).request.change.command.record.evidence),null);
  await page.getByLabel("Motivazione e riscontri").fill("Nuova nota");
  assert.equal(await page.getByRole("button",{name:"Conferma nella bozza"}).count(),0);
  await page.getByRole("combobox",{name:"Decisione"}).selectOption({label:"Documenta la fonte"});
  assert.ok(await page.getByRole("button",{name:"Rivedi decisione"}).isDisabled());
  for(const label of ["Autore","Titolare","URL dell’opera","Licenza","URL della licenza","Vincoli","Modifiche apportate"])
    await page.getByRole("region",{name:"Diritti degli allegati"}).getByLabel(label,{exact:true}).fill(label.startsWith("URL")?"https://example.org/test":"Prova");
  await click("Rivedi decisione");
  await page.getByText("Fonte documentata · Nuova nota").waitFor();
  assert.equal(await page.evaluate(()=>document.querySelector("details").scrollWidth<=document.querySelector("details").clientWidth),true);
  await click("Conferma nella bozza");
  assert.equal(await page.evaluate(()=>calls.at(-1).request.change.command.record.evidence.holder),"Prova");
  console.log("OK diritti, filtri, revoca proposta, conferma");
  console.log("OK riordino, annulla, percorso trasversale, conferma, preferiti, larghezza ridotta");
} finally { await browser?.close(); await server.close(); }
