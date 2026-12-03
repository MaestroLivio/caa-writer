# CAA Writer 0.16.9 — Significati giusti e scelte manuali stabili

Data: 3 dicembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

- **«amo» non è più l'amo da pesca quando il contesto parla d'amore.** «Io
  amo la pizza» riceve il pittogramma del verbo *amare*; «Vado a pescare con
  l'amo» riceve quello del gancio da pesca. La scelta è deterministica,
  offline e spiegabile: il lessico ha due concetti distinti con indizi di
  contesto.
- **«mi piace» non riceve più il pittogramma «non mi piace».** Le due
  espressioni hanno concetti e pittogrammi distinti; la forma negativa non
  viene più associata automaticamente alla frase affermativa.
- **Il pittogramma scelto a mano resta fermo mentre si scrive.** La scelta
  viene salvata nell'unità (simbolo, blocco, visibilità, modificatori) anche
  nell'app desktop. La chiave dell'unità ora dipende dalla parola e dalla sua
  occorrenza, non dall'indice: scrivere all'inizio del paragrafo non sposta
  più il pittogramma bloccato su un'altra parola. Sbloccare l'unità ripristina
  il risultato automatico; le chiavi salvate dalle versioni precedenti restano
  valide finché la parola non cambia.

## Verifiche

Build, test frontend/Rust e verifica dell'APK firmato sono eseguiti dal workflow
GitHub Actions `release` del tag `v0.16.9`. I numeri reali di dimensione e
SHA-256 sono pubblicati negli asset della release.
