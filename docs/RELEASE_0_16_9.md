# CAA Writer 0.16.9 — Significati giusti e scelte manuali stabili

Data: 3 dicembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

### «amo»: il contesto decide tra amare e l'amo da pesca

Il lessico ora distingue due concetti:

- **amare** (verbo): «Io amo la pizza», «Ti amo», «Amo la musica»;
- **amo** (nome, gancio da pesca): «Vado a pescare con l'amo», «L'amo è
  attaccato alla lenza».

La scelta usa indizi di contesto dichiarati nel lessico, è deterministica e
funziona senza rete. Fino alla 0.16.8 «amo» finiva sempre sul pittogramma
ARASAAC del gancio, anche in «Io amo la pizza».

### «mi piace» non è «non mi piace»

«mi piace» e «non mi piace» sono ora espressioni del lessico con concetti e
pittogrammi distinti. La frase affermativa non riceve più, per l'ordine dei
simboli personali salvati, il pittogramma negativo «non gradire / non mi
piace».

### Il pittogramma scelto a mano non si sposta più

La scelta fatta nel pannello viene salvata nell'unità (simbolo, blocco,
visibilità, modificatori) anche nell'app desktop. La chiave dell'unità ora è
`paragrafo:parola:occorrenza`, non `paragrafo:indice`: scrivere una parola
all'inizio del paragrafo non sposta più la scelta su un'altra parola.

Sbloccare l'unità ripristina la simbolizzazione automatica. Le chiavi salvate
dalle versioni precedenti restano valide finché la parola non cambia.

## Verifiche

Build, test frontend/Rust e verifica dell'APK firmato sono eseguiti dal workflow
GitHub Actions `release` del tag `v0.16.9`. I numeri reali di dimensione e
SHA-256 sono pubblicati negli asset della release.
