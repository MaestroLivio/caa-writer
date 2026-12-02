# CAA Writer 0.16.7 — versione web con pittogrammi ARASAAC

Data: 28 novembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

- **Versione web (PWA)**: pacchetto statico `CAA-Writer_0.16.7_web.zip` che
  funziona nel browser senza il motore nativo. Va pubblicato su un host statico
  con HTTPS: senza HTTPS il service worker (e quindi la cache offline) non è
  disponibile.
- **Solo funzioni reali nel browser**: scrittura, formattazione, impaginazione
  del foglio, «TUTTO MAIUSCOLE», stampa tramite la finestra del browser,
  lettura vocale di sistema e ricerca dei pittogrammi ARASAAC. Le funzioni del
  motore Rust restano visibili ma disabilitate con la spiegazione, non
  simulate.
- **Pittogrammi ARASAAC online**, con credito Sergio Palao / Governo di
  Aragona / CC BY-NC-SA 4.0; la ricerca manuale «Cerca pittogramma» applica la
  scelta alla parola selezionata e la conserva.
- **«TUTTO MAIUSCOLE» in tutta l'interfaccia**, non solo nel documento.
- **Zoom bloccato** e impaginazione verificata su tablet (1024×768, 768×1024).
- **Offline corretto**: la PWA si riapre senza rete dopo la prima visita.
- **APK Android firmato** con la chiave permanente del progetto (v2 e v3,
  allineato a 16 KiB): si installa direttamente, senza Play Store. La build
  locale ora sopravvive anche ai dischi exFAT, dove i file AppleDouble `._*`
  facevano fallire R8.

## Verifiche

Build, test e verifica dei bundle sono eseguiti dal workflow GitHub Actions
`release` associato al tag `v0.16.7`. La diagnostica funzionale della PWA è
stata eseguita in Chromium e WebKit sulla build di produzione; dettagli in
`docs/RELEASE_0_16_7.md`.
