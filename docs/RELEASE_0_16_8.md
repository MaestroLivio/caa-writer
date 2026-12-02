# CAA Writer 0.16.8 — Global Symbols solo con contenuti espliciti

Data: 2 dicembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

### Global Symbols disattivato per impostazione predefinita

Global Symbols è un repertorio internazionale che può restituire materiale non
adatto a bambini e a scuola. In questa versione:

- è **spento** in ogni installazione e non viene più scaricato al primo avvio;
- nelle impostazioni l'opzione si può attivare **solo** se «Mostra contenuti
  espliciti (adulti)» è già attiva;
- disattivando i contenuti espliciti, Global Symbols si disattiva con essi,
  anche se era attivo;
- il motore non interroga più Global Symbols nella ricerca federata, nelle
  alternative inglesi e nella risoluzione automatica, e non restituisce i
  simboli del pacchetto `globalsymbols` già importato;
- il Gestore pacchetti mostra la spiegazione e non avvia il download del
  pacchetto Global Symbols senza l'opzione;
- con i contenuti espliciti attivi compare un **banner permanente in ogni
  schermata**, con i pulsanti «Impostazioni» e «Disattiva ora».

La regola è applicata una sola volta nell'interfaccia (ogni modifica delle
preferenze passa dallo stesso punto) e verificata anche dal motore, che la
rilegge dalle preferenze salvate. Quando le preferenze cambiano, la cache dei
paragrafi viene invalidata per non riproporre simboli della fonte appena
disattivata.

### APK Android universale più leggero

Le risorse del motore (dizionari, pittogrammi core, template e schede) non sono
più incorporate nella libreria nativa e duplicate per ogni ABI: sono asset
dell'APK, presenti una sola volta, ed estratte nella cartella dati al primo
avvio. L'APK resta **universale** (arm64-v8a, x86_64 e armeabi-v7a).

### Versione web

La PWA contiene le stesse correzioni di interfaccia. Nel browser Global Symbols
non è disponibile: i pittogrammi arrivano dalla API pubblica ARASAAC, con
credito Sergio Palao / Governo di Aragona / CC BY-NC-SA 4.0.

## Verifiche

- Build frontend (`npm run build`) e test TypeScript (`npm run test:frontend`).
- Test Rust (`cargo test`), compresi i nuovi test che verificano che Global
  Symbols resti spento senza entrambe le opzioni e che la ricerca non restituisca
  il pacchetto `globalsymbols`.
- Build dell'APK firmato, verifica di firma/allineamento e dimensione: riportate
  nei log del workflow `release` del tag `v0.16.8`.
