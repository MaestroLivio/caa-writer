# CAA Writer 0.17.0 — Horizon Large e soglie calibrate

Data: 3 dicembre 2026

> **⚠️ Versione in sviluppo iniziale (alfa): usala a tuo rischio, senza garanzie.**
> Dettagli in [`DISCLAIMER.md`](../DISCLAIMER.md).

**PWA online: <https://maestrolivio.github.io/CAAWriter/>**

## Modifiche

### Motore semantico Horizon Large

Il motore locale passa a **Horizon Large**
(`Horizon-Labs/multilingual-zeroshot-large`, Apache-2.0, 568 milioni di
parametri, XLM-RoBERTa-large). Sostituisce Horizon Small nello stesso
pacchetto obbligatorio: l'aggiornamento riconosce i pesi mancanti e li scarica
al primo avvio. L'installazione rimuove i pesi del modello precedente, quindi
sul disco non restano due modelli.

Il download passa da circa 302 MB a **circa 1,5 GB**. La prima analisi dopo
l'installazione richiede qualche secondo in più; l'editor carica i pesi in
anticipo quando si apre, così la prima richiesta non scade.

### Soglie ricalibrate sul modello nuovo

Le soglie precedenti erano tarate su Horizon Small. Applicate a Large davano
solo 155 risposte corrette su 649: il modello grande sembrava inutile. La
calibrazione eseguita su Large (451 campioni, verifica su 196 casi holdout)
porta a:

- **308 risposte corrette su 649 (47,46%)**, contro 147 (22,65%) di Small;
- copertura 55,47%, precisione 85,6% sui suggerimenti;
- holdout: 51,5% di copertura, 88,1% di precisione, 45,4% di accuratezza.

La disambiguazione dei pittogrammi, l'unico flusso che applica da solo le
scelte, resta 35/35 per entrambi i modelli. Il margine di applicazione di quel
task è mantenuto a 0,20 (sopra lo 0,01 misurato) perché le alternative reali
sono più di due. Gli altri task propongono e non modificano il documento.

### Un solo scheduler e risposte obsolete scartate

Il rerank durante la digitazione ha ora un solo scheduler in `CaaEditor`. Usa
la chiave stabile `unit_key`, una firma di frase e candidati e rilegge il token
prima di applicare; una risposta arrivata dopo un cambio di testo viene
scartata. `UniversalEditor` applica le stesse regole, al massimo a 6 unità.

### «Verifica simboli» su richiesta

Nuovo comando **Revisione > Semantica > Verifica simboli**. Esamina fino a 12
unità del documento, elenca i suggerimenti del modello con il margine e **non
modifica nulla**: serve a rivedere un documento già scritto, dove il rerank
automatico non è ancora passato. Gli altri usi valutati (simbolizzazione
inline, applicazione estesa, deduplica, predizione) sono documentati come non
implementati in `docs/PLAN_HORIZON.md`.

## Verifiche

- `npm run build`: 0 errori.
- `cargo test`: 358 test superati, 0 falliti (1 test di download live ignorato
  per scelta).
- `npm run test:frontend`: 75/75.
- Corpus semantico: 308/649 corrette con le soglie ricalibrate.
- Build, test e verifica dell'APK firmato sono eseguiti dal workflow GitHub
  Actions `release` del tag `v0.17.0`. Dimensioni e SHA-256 reali degli
  artefatti sono pubblicati negli asset della release.

## Limiti dichiarati

- 1,7–2,0 GB di RAM con la sessione attiva: la misura su una macchina da 4 GB
  reali non è stata eseguita.
- Android e iOS non sono stati provati con Horizon Large; il download da
  1,5 GB e la memoria sono i punti da verificare prima di distribuire l'APK.
- Le soglie vengono da un corpus italiano sintetico, non da annotazioni
  cliniche, e vanno riverificate su dati reali.
- Il download è obbligatorio al primo avvio e richiede una connessione stabile.
