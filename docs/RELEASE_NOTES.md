# CAA Writer 0.16.8 — Global Symbols solo con contenuti espliciti

Data: 2 dicembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

- **Global Symbols disattivato per impostazione predefinita.** Il repertorio
  inglese online non è filtrato per l'infanzia e non viene più scaricato al
  primo avvio.
- **Si attiva solo con i contenuti espliciti.** Nelle impostazioni l'opzione
  Global Symbols resta disabilitata finché «Mostra contenuti espliciti (adulti)»
  non è attiva; disattivando quest'ultima, Global Symbols si disattiva con essa.
- **Banner permanente.** Con i contenuti espliciti attivi compare un avviso in
  ogni schermata, con i pulsanti per aprire le impostazioni o disattivarli
  subito.
- **Motore coerente.** Ricerca federata, alternative inglesi e risoluzione
  automatica non interrogano Global Symbols e la ricerca locale non restituisce
  il pacchetto `globalsymbols` finché l'opzione non è attiva. La cache dei
  paragrafi viene invalidata al cambio delle preferenze.
- **APK Android universale più leggero.** Le risorse del motore sono asset
  dell'APK, presenti una sola volta invece che duplicate per ogni ABI, ed
  estratte al primo avvio. L'APK resta universale.
- **PWA aggiornata** con le stesse correzioni; nel browser i pittogrammi
  arrivano dalla API pubblica ARASAAC.

## Verifiche

Build, test frontend/Rust e verifica dell'APK firmato sono eseguiti dal workflow
GitHub Actions `release` del tag `v0.16.8`. I numeri reali di dimensione e
SHA-256 sono pubblicati negli asset della release.
