import assert from "node:assert/strict";
import test from "node:test";
import { filterExplicit, isExplicitContent } from "../../.test-build/content-filter.js";

test("i termini espliciti sono riconosciuti", () => {
  assert.equal(isExplicitContent("vagina"), true);
  assert.equal(isExplicitContent("pap test"), true);
  assert.equal(isExplicitContent("testicoli"), true);
  assert.equal(isExplicitContent("vaginal"), true);
  assert.equal(isExplicitContent("Penises"), true);
  assert.equal(isExplicitContent("sexual intercourse"), true);
  assert.equal(isExplicitContent("masturbating"), true);
  assert.equal(isExplicitContent("Pictogram for oral sex"), true);
  assert.equal(isExplicitContent("lavagna"), false);
  assert.equal(isExplicitContent("salvagente"), false);
  assert.equal(isExplicitContent("Essex"), false);
  assert.equal(isExplicitContent("cockatiel"), false);
});

test("il filtro rimuove contenuti espliciti in italiano e in inglese", () => {
  const items = [
    { label: "lavagna" },
    { label: "vagina" },
    { label: "tovagliolo" },
    { label: "sexual intercourse" },
  ];
  const safe = filterExplicit(items, (item) => [item.label], false);
  assert.deepEqual(safe.map((item) => item.label), ["lavagna", "tovagliolo"]);
  assert.equal(filterExplicit(items, (item) => [item.label], true).length, 4);
});

import { explicitToken, explicitSymbol, explicitOnline } from "../../.test-build/content-filter.js";
import { compactTokens } from "../../.test-build/universal/element-caa.js";

test("documento e pannello considerano la parola selezionata anche con etichetta neutra", () => {
  const neutral = { surface: "lavagna", symbol_label: "oggetto", symbol_id: "arasaac.picto.7202" };
  assert.equal(explicitToken(neutral), false);
  for (const field of ["surface", "lemma", "caption", "concept_label", "symbol_label", "meaning", "concept_id"]) {
    assert.equal(explicitToken({ ...neutral, [field]: "GENITALE" }), true, field);
  }
  for (const word of ["mestruazione", "spermatozoo", "rivista pornografica", "sessuali", "vaginali"]) {
    assert.equal(isExplicitContent(word), true, word);
  }
  for (const word of ["penna", "penetrante", "Paese", "seno di pollo", "chicken breast", "Ernesto"]) {
    assert.equal(isExplicitContent(word), false, word);
  }
});

test("l'identità ARASAAC sopravvive a rinomina, composizione e salvataggio dei token", () => {
  for (const id of ["arasaac.picto.3362", "picto_3362.png", "caa.pair.2608.3362"]) {
    assert.equal(explicitSymbol({ symbol_id: id, label: "corpo" }), true);
  }
  assert.equal(explicitSymbol({ symbol_id: "custom.3362" }), false);
  assert.equal(explicitSymbol({ source_url: "https://arasaac.org/pictograms/3362" }), true);
  const token = {surface:"corpo", composition:[{symbol_id:"arasaac.picto.3362", label:"parte"}]};
  assert.equal(explicitToken(token), true);
  assert.equal(explicitToken(compactTokens([token])[0]), true);
});

test("i dati originali dei risultati online prevalgono sul titolo neutro", () => {
  const item = {id:"3362",provider:"arasaac",title:"corpo",source:"ARASAAC"};
  assert.equal(explicitOnline(item), true);
  assert.equal(explicitOnline({...item,provider:"altro"}), false);
  assert.equal(explicitOnline({...item,id:"7202",explicit:true}), true);
  assert.equal(explicitOnline({...item,id:"7202",page_url:"https://example.org/adult/sexual-content"}), true);
});

test("una copia personale rinominata usa la fonte del solo simbolo corrente", () => {
  const match = {symbol_id:"personal.7", label:"corpo", source_url:"https://arasaac.org/pictograms/3362"};
  const token = {symbol_id:"personal.7", surface:"corpo", alternatives:[match]};
  assert.equal(explicitToken(token), true);
  assert.equal(explicitToken(compactTokens([token])[0]), true);
  assert.equal(explicitToken({...token, symbol_id:"personal.8"}), false);
  assert.equal(explicitSymbol({text:"capo", spoken_text:"genitale"}),true);
});
