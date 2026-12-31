# Changelog

Tutte le date sono in formato ISO (AAAA-MM-GG). Il progetto segue SemVer:
`MAJOR` per cambi incompatibili del formato o delle preferenze, `MINOR` per
funzionalità compatibili, `PATCH` per correzioni compatibili.

## 0.20.1 — 2026-12-31

- Il filtro dei contenuti espliciti ora copre anche il pannello Simboli, le anteprime e le alternative negli editor.
- La ricerca controlla anche gli identificativi ARASAAC noti e i sinonimi, inclusi i risultati già in memoria.
- Aggiunti i registri e gli strumenti per riprodurre localmente nell’Editor Universale le modifiche a 802 posizioni e la revisione semantica di 90 di queste.

## 0.20.0 — 2026-12-29

- Aggiornati tutti i 350 materiali dei nove pacchetti tramite l’Editor Universale.
- Aggiunti percorsi di lettura, checklist reversibili, controlli per il ritaglio e navigazione da tastiera.
- Introdotti aggiornamenti locali per pacchetto con controllo di integrità, ripristino e protezione delle copie personali.
- Allineati gli strumenti di redazione, la CLI, il server MCP e la skill. Le operazioni editoriali sono riservate alle build di sviluppo.
- Restano da verificare alcune attribuzioni, la stampa fisica e l’uso assistito. Vedi le note della versione.

## 0.19.2 — 2026-12-27

- Corretto il collegamento dei concetti ai pittogrammi ARASAAC indicati esplicitamente dal lessico: con un catalogo appena generato il simbolo automatico poteva sostituirli. Ora il riferimento esplicito prevale e il manifest usa direttamente quell'identificativo.
- Include ONNX Runtime e Horizon su Android a 64 bit introdotti nella 0.19.1.

## 0.19.1 — 2026-12-27

- ONNX Runtime integrato nell'APK. Horizon è facoltativo su Android a 64 bit, con verifica del runtime prima del download e impostazioni dedicate per la memoria.

## 0.19.0 — 2026-12-27

- Google Drive facoltativo per profilo su macOS e Windows, con invio automatico e recupero manuale.
- Primo avvio offline e pacchetti selezionabili. Android usa le regole locali e non richiede Horizon o Piper desktop.
- Ripresa del download Horizon, avanzamento per byte e verifica SHA-256 dei file.
- Protezioni per il salvataggio dei documenti e sospensione dell'apertura automatica degli installer non verificati.

## 0.18.1 — 2026-12-05

### Correzioni

- **Pannello Simbolo senza sovrapposizioni.** Nell’editor universale e
  nell’editor Utilizzatore le etichette lunghe restano dentro la propria
  tessera e vanno a capo su due righe; il nome della fonte viene troncato con
  i puntini. I titoli dei risultati online non escono più dalla tessera.
- **Risultati locali e online separati.** Due intestazioni distinte evitano che
  le due file di pittogrammi sembrino una griglia rotta. La griglia locale non
  usa più un’altezza fissa con scorrimento interno, che tagliava le tessere a
  metà: scorre l’intero pannello.
- **Tessere coerenti** anche nella finestra «Cambia pittogramma» e nella striscia
  delle parole frequenti, con immagini a dimensione fissa e testo contenuto.

## 0.18.0 — 2026-12-04

- **Pittogrammi contestuali durante la scrittura.** Editor e pannello Simbolo
  mostrano la stessa associazione, comprese le affinità proposte dal motore.
  Le associazioni bloccate restano protette.
- **Completamento delle parole** nell’editor di testo, nelle pagine di testo
  dell’editor universale e nell’editor Utilizzatore. Fino a tre proposte con
  pittogramma se disponibile, selezionabili con clic o `Ctrl+1/2/3`.
  Le impostazioni consentono di disattivare la fascia o cambiare combinazione.
- **Impostazioni per categorie** e ricerca locale e online condivisa tra
  pannello Simbolo e Utilizzatore. Global Symbols si attiva dal pannello,
  senza download del repertorio, e il filtro dei metadati resta indipendente.

## 0.17.0 — 2026-12-03

### Modifiche

- **Motore semantico Horizon Large.** Il modello locale passa a
  `Horizon-Labs/multilingual-zeroshot-large` (Apache-2.0, 568M parametri,
  XLM-RoBERTa-large) nello stesso pacchetto obbligatorio; il download passa da
  circa 302 MB a circa 1,5 GB e l'installazione rimuove i pesi del modello
  precedente, senza doppio download a regime.
- **Soglie ricalibrate sul modello nuovo.** Con i margini tarati su Horizon
  Small il modello grande dava 155/649 risposte corrette (23,88%); con la
  calibrazione su Large si arriva a **308/649 (47,46%)**, copertura 55,47% e
  holdout 51,5% di copertura con 88,1% di precisione.
- **Un solo scheduler di rerank** in `CaaEditor`, con chiave stabile
  `unit_key`, firma di frase e candidati e rilettura del token prima di
  applicare; le risposte obsolete vengono scartate. `UniversalEditor` applica
  le stesse regole a un massimo di 6 unità e carica i pesi all'apertura.
- **«Verifica simboli» su richiesta** (Revisione > Semantica): esamina fino a
  12 unità, elenca i suggerimenti con il margine e non modifica il documento.

### Limiti

- Android e iOS non sono stati provati con Horizon Large; 1,7–2,0 GB di RAM
  con la sessione attiva.

## 0.16.9 — 2026-12-03

### Correzioni

- I nomi dei file MSI negli allegati GitHub usano i punti al posto degli spazi
  («CAA.Writer_…»): il workflow ora normalizza i nomi prima di calcolare
  `SHA256SUMS-windows-x64.txt`, così `sha256sum -c` trova davvero i file
  pubblicati. Nella 0.16.8 il file dei checksum elencava ancora i nomi con lo
  spazio.
- **«amo» non è più l'amo da pesca quando il contesto parla d'amore.** Il
  lessico ha ora il verbo «amare» e il nome «amo» (gancio da pesca) come
  concetti distinti, con indizi di contesto: «Io amo la pizza» riceve il
  pittogramma di *amare*, «Vado a pescare con l'amo» quello del gancio. La
  scelta resta deterministica e offline.
- **«mi piace» non riceve più il pittogramma «non mi piace».** «mi piace» e
  «non mi piace» sono espressioni del lessico con concetti e pittogrammi
  distinti (ARASAAC «piacere» e «non gradire»); la forma negativa non viene
  più scelta per la frase affermativa.
- **Il pittogramma scelto a mano resta fermo mentre si scrive.** La scelta
  ora viene salvata nella stessa unità (simbolo, blocco, visibilità,
  modificatori) anche nell'app desktop; la chiave dell'unità è legata alla
  parola e alla sua occorrenza, non all'indice, quindi scrivere all'inizio del
  paragrafo non sposta più il pittogramma bloccato su un'altra parola.
  Sbloccare l'unità ripristina il risultato automatico. Le chiavi salvate
  dalle versioni precedenti restano valide finché la parola non cambia.

## 0.16.8 — 2026-12-02

### Global Symbols disattivato salvo contenuti espliciti

- **Global Symbols è disattivato per impostazione predefinita** e non viene più
  scaricato al primo avvio: quel repertorio non è filtrato per l'infanzia.
- L'opzione «Global Symbols» nelle impostazioni si può attivare **solo** quando
  «Mostra contenuti espliciti (adulti)» è attiva; disattivando quest'ultima,
  Global Symbols si disattiva con essa. La regola è applicata in un solo punto
  dell'interfaccia e verificata anche dal motore.
- Il motore non interroga Global Symbols (ricerca federata, alternative
  inglesi, risoluzione automatica) e non restituisce simboli del pacchetto
  `globalsymbols` finché l'opzione non è attiva; quando le preferenze cambiano,
  la cache dei paragrafi viene invalidata.
- Con i contenuti espliciti attivi compare un **banner permanente in ogni
  schermata**, con i pulsanti per aprire le impostazioni o disattivarli subito.
- Il Gestore pacchetti spiega perché Global Symbols è disattivato e non ne
  avvia il download senza l'opzione.

### APK Android firmati e installabili

- Le build Android di distribuzione producono automaticamente un APK release
  firmato con la chiave permanente del progetto (RSA 4096 bit), senza passaggi
  manuali di firma da parte dell'utente né root o ADB.
- Firma Gradle con schemi v1, v2 e v3; l'APK è allineato a 4 byte e a pagine da
  16 KiB e viene verificato (firma, impronta del certificato, SHA-256) prima di
  essere copiato in `dist-release/`.
- Le release GitHub accettano solo APK firmati e verificati; i job Android
  falliscono se i secret della chiave non sono configurati.
- Chiave privata e password restano fuori dal repository: in locale in
  `~/.caa-writer/android`, in CI nei secret `ANDROID_KEYSTORE_*`.
- Procedura di backup, ripristino e verifica documentata in
  `docs/ANDROID_SIGNING.md`.
- Sui dischi exFAT e sulle cartelle condivise macOS crea file AppleDouble
  `._*` che R8 legge come classi (`._Logger.class`) e che fermavano la build.
  La pulizia in `app/build.gradle.kts` ora avviene nei task Gradle giusti,
  compatibile con la cache di configurazione di Gradle 9.
- **APK universale più leggero**: le risorse del motore (dizionari, pittogrammi
  core, template, schede) non sono più incorporate nella libreria nativa con
  `include_bytes!` e quindi duplicate per ogni ABI. Ora sono asset dell'APK,
  presenti una sola volta, ed estratte nella cartella dati al primo avvio.

## 0.16.7 — 2026-11-28

### Versione web (PWA) con pittogrammi ARASAAC online

- **PWA pubblicata**: <https://maestrolivio.github.io/CAAWriter/> (GitHub Pages).
  Il workflow `pages.yml` pubblica la stessa build anche su
  <https://maestrolivio.github.io/caa-writer/>.
- Nuova build `npm run build:web`: la stessa interfaccia funziona nel browser
  senza il motore nativo, con manifest, icone e service worker.
- Nel browser restano solo le funzioni realmente operabili: scrittura,
  formattazione, impaginazione del foglio, stampa tramite la finestra del
  browser, lettura vocale di sistema e ricerca dei pittogrammi. Le funzioni che
  richiedono Rust restano visibili ma disabilitate con la spiegazione, invece di
  essere simulate. Schede web: Home, Inserisci, Layout, Visualizza.
- «TUTTO MAIUSCOLE» vale ora per tutta l'interfaccia, non solo per il
  documento: la regola CSS globale agisce su ogni testo visibile, mentre il
  testo salvato non viene riscritto.
- Blocco del ridimensionamento: viewport senza zoom, `touch-action` e
  soppressione dei gesti; la scala è gestita dall'app.
- Pittogrammi ARASAAC cercati nella API pubblica (`api.arasaac.org`), immagini
  da `static.arasaac.org`, cache locale delle ricerche, credito Sergio Palao /
  Governo di Aragona / CC BY-NC-SA 4.0 nell'interfaccia.
- Un 404 della API significa «parola senza pittogramma» e non interrompe più la
  simbolizzazione del resto della frase; un 429 sospende le richieste per 30 s.
- Nuovo comando «Cerca pittogramma» nella scheda Inserisci: ricerca libera,
  scelta applicata alla parola selezionata e conservata dopo la rianalisi e
  dopo il ricaricamento.
- I nomi propri non ricevono pittogrammi automatici («Maria», «Marco»): la
  regola considera una parola solo se compare con l'iniziale maiuscola.
- Bozza nel `localStorage` con titolo, testo, JSON dell'editor e ora del
  salvataggio; «Scarica copia .txt» esporta in maiuscolo quando l'opzione è
  attiva.
- Lettura vocale tramite `speechSynthesis`, con voce italiana (`it-IT`) anche
  quando la lingua dell'interfaccia è abbreviata in `it`.

### Offline della PWA corretto

- Il service worker mette in cache anche gli asset con hash leggendoli da
  `index.html`, così la prima riapertura senza rete non resta con la pagina
  bianca.
- La ricerca nella cache ora ignora l'intestazione `Vary` e ripiega sull'URL:
  gli host che aggiungono `Vary: Origin` agli asset non impediscono più di
  servirli offline.

### Verifiche

- Diagnostica reale con Chromium e WebKit (motore di Safari) sulla build di
  produzione: simbolizzazione ARASAAC, ricerca manuale, persistenza della
  scelta, maiuscole, stampa, zoom, impaginazione a 1024×768, 768×1024 e 390×844
  senza scorrimento orizzontale.
- Offline verificato spegnendo davvero il server: la PWA si riapre con la
  schermata iniziale e la bozza.

## 0.16.6 — 2026-11-27

### Forme di «volere» e miniature fedeli

- Le forme flesse di «volere», incluso «vorrei», vengono ricondotte al lemma e
  al concetto `action.want`; il pittogramma viene inserito automaticamente e
  resta modificabile dall'utente.
- La ricerca per affinità usa il lemma per tutte le forme irregolari elencate
  nel paradigma.
- La miniatura della pagina attiva viene catturata dal rendering effettivo,
  aggiornata dopo le modifiche e ogni 10 secondi; l'SVG resta il ripiego.

## 0.16.5 — 2026-11-27

### Correzioni editor, miniature e pittogrammi

- Le miniature dell’editor universale usano il renderer SVG condiviso con
  stampa/PDF e rispettano il filtro dei contenuti espliciti.
- Nel menu contestuale dell’editor utente è possibile cambiare il testo
  mantenendo il pittogramma, aprire le alternative e ascoltare la parola.
- Il pannello Suggerimenti e comandi può essere trasformato in una palette
  flottante trascinabile; posizione e larghezza sono ricordate per profilo.
- Rimossa la tastiera flottante dall’editor utente.
- I pittogrammi inseriti automaticamente come ripiego non vengono salvati come
  override bloccati, così restano sostituibili e non si trascinano al testo nuovo.

## 0.16.4 — 2026-11-26

### Scelte manuali stabili e repertori esterni prioritari

- La sintesi vocale disattivata non mostra più inviti a riattivarla.
- Gli override manuali per occorrenza vengono marcati come bloccati anche dopo
  la rianalisi, impedendo al reranking automatico di sostituirli.
- ARASAAC precede Global Symbols nei risultati; il pacchetto interno CAA Writer
  non viene più distribuito e, in aggiornamento, le associazioni salvate vengono
  migrate verso un simbolo esterno dello stesso concetto quando disponibile.
- «Cagnolino» è riconosciuto come forma del concetto «cane».
- Il filtro dei contenuti espliciti riconosce anche etichette e significati in
  inglese, con corrispondenza a parola intera per limitare i falsi positivi.

## 0.16.3 — 2026-11-26

### macOS: bundle autosufficiente, senza dipendenze da Homebrew o dalla cartella di sviluppo

Nel bundle macOS 0.16.2 `caa-writer`, `caa-cli` e `caa-mcp` caricavano
`libdav1d.7.dylib` da `/opt/homebrew/opt/dav1d/lib/`, un percorso esterno
all'applicazione. L'app non era quindi autosufficiente e poteva richiedere
accesso a volumi esterni o non avviarsi su un Mac senza quella libreria.

- `libdav1d.7.dylib` viene copiata in `Contents/Frameworks` e tutti e tre i
  binari la caricano da `@rpath`.
- Il workflow macOS usa `scripts/sign_macos.sh` prima di creare gli artefatti.
- La firma fallisce se gli eseguibili mantengono dipendenze verso Homebrew,
  `/Volumes` o cartelle utente, o se `libdav1d` non è presente nel bundle.

## 0.16.2 — 2026-11-26

### Windows: la lettura non apre più la finestra «piper.exe — Errore di sistema»

A ogni frase da pronunciare compariva una finestra di sistema che chiedeva di
chiudere il programma:

```text
piper.exe - Errore di sistema
L'esecuzione del codice non può proseguire perché piper_phonemize.dll
non è stato trovato. Per risolvere il problema, prova a reinstallare il
programma.
```

(al posto di `piper_phonemize.dll` anche `espeak-ng.dll`). La causa non era il
download: `piper_windows_amd64.zip` veniva estratto correttamente in
`<dati>/voice/piper/piper/` con DLL, `espeak-ng-data` e modello ONNX. Era il
passaggio successivo, `link_engine`, a copiare **solo** `piper.exe` in
`<dati>/voice/bin/`: il loader di Windows cerca le DLL nella cartella
dell'eseguibile, non le trovava e apriva il dialogo a ogni lettura.

- Su Windows il motore si esegue dal runtime estratto, con DLL ed
  `espeak-ng-data` accanto; la copia incompleta lasciata dalle versioni
  precedenti viene rimossa.
- `voice::runtime_is_complete` scarta un `piper.exe` isolato: le installazioni
  già rotte passano al runtime integro **senza riscaricare nulla**, e
  `voice_status` dichiara `system` finché il motore non è completo.
- `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX)` all'avvio e
  prima di ogni processo figlio: se una DLL manca davvero, l'errore resta un
  errore di avvio e la lettura ricade sulla voce di sistema, senza finestre di
  sistema da chiudere.
- Il download della voce verifica il runtime dopo l'estrazione e fallisce con
  un messaggio esplicito invece di dichiarare installato un motore inutilizzabile.

## 0.16.1 — 2026-11-25

### L'aggiornamento dall'app funziona di nuovo, il bundle macOS non è più «danneggiato»

La 0.16.0 ha rinominato gli asset della release con lo schema del bundler
(`CAA.Writer_0.16.0_aarch64.dmg`), mentre il controllo aggiornamenti cerca i
nomi stabili (`CAA-Writer_0.16.0_macos-arm64.dmg`): il programma vedeva la
versione nuova ma il download si fermava su «Non esiste un pacchetto di
aggiornamento per macos-aarch64». Inoltre il bundle macOS era firmato solo dal
linker, e Gatekeeper lo segnalava come danneggiato.

- Il workflow pubblica di nuovo `CAA-Writer_<versione>_macos-arm64.dmg` e
  `CAA-Writer_<versione>_windows-x64-setup.exe`; l'app installata 0.16.0
  riconosce questi nomi, quindi vede l'aggiornamento e lo scarica dal
  programma. La release genera solo macOS Apple Silicon e Windows x64: le
  build macOS Intel e Linux non vengono più prodotte.
- `packages::update_asset` accetta sia i nomi stabili sia quelli del bundler,
  con test sui nomi reali della release e sul rifiuto di indirizzi fuori dal
  repository.
- macOS: la `.app` viene costruita senza firma del bundler e poi firmata
  ad-hoc per intero con `codesign --force --deep --sign -`, così la firma
  include `Info.plist`, i sidecar e le risorse; il DMG è creato con `hdiutil`
  dall'app già firmata. Una verifica in CI fallisce se Gatekeeper risponde
  ancora «code has no resources but signature indicates they must be present».
  Senza certificato Developer ID resta l'avviso «Apri comunque» al primo
  avvio, ma il DMG non è più dichiarato danneggiato.
- Impostazioni → Informazioni: pulsante «Controlla aggiornamenti» con esito
  esplicito e «Scarica <versione>» che avvia il download del pacchetto giusto.

## 0.16.0 — 2026-11-23

### La libreria si aggiorna per singolo pacchetto

L'app vedeva che nel repository esisteva una versione più recente della
libreria, ma non offriva alcun modo per applicarla. Ora ogni categoria è un
pacchetto con una versione propria e si aggiorna da sola.

- `resources/library/manifest.json` dichiara `packages`: `id`, `name`,
  `version`, `updated_at`, `documents`. La versione è indipendente per
  pacchetto (oggi `2026.11` per tutti i nove).
- Per ogni pacchetto si confrontano tre versioni: **installata** nel profilo,
  **inclusa** nell'app, **pubblicata** nel repository. Lo stato dichiara
  `aggiornato` oppure `aggiornabile` e l'azione consigliata (`inclusa`,
  `repository`, `nessuna`).
- L'aggiornamento copia solo i documenti del pacchetto scelto in
  `<data-dir>/library`: la copia dell'utente prevale su quella inclusa e i
  materiali degli altri pacchetti non vengono toccati. Non si duplicano i
  150 MB della libreria completa.
- Funziona anche offline: la sorgente `inclusa` legge i file dell'app, la
  sorgente `repository` scarica dal branch `main`, `auto` prova il repository e,
  se la rete manca, usa la copia inclusa dichiarandolo.
- Sostituire una versione già installata e diversa richiede `confirm: true`:
  niente downgrade o sovrascritture silenziose.
- Nuova scheda didattica del pacchetto (`library.package.outline`): obiettivi
  dichiarati, pubblico, sottocategorie, documenti, pagine ed elementi.

### Interfaccia

- Gestore pacchetti: sezione «Pacchetti della libreria» riscritta con versione
  inclusa, installata e del repository per ogni categoria, avviso visibile sui
  pacchetti da aggiornare, pulsante «Aggiorna pacchetto» per ciascuno,
  «Aggiorna tutti», stato letto con `aria-live`, bersagli ≥ 44 px.
- Scheda didattica espandibile per pacchetto (obiettivi, sottocategorie,
  pubblico) senza aprire i documenti.
- Libreria: il pulsante «Pacchetti» mostra il numero di aggiornamenti
  disponibili e una fascia in cima permette di aggiornare subito o di scegliere
  il singolo pacchetto.
- Riga «Libreria materiali» negli aggiornamenti: non rimanda più a una
  prossima release, aggiorna i pacchetti.
- Centro download: barre con `role="progressbar"` e valori accessibili,
  percentuale annunciata con `aria-live`.

### Design e accessibilità

- Passaggio di coerenza su `src/app.css`: indicatori di focus da 3 px con
  offset su link, pulsanti, campi e elementi con `tabindex`, raggi e spaziature
  da token, testo secondario con contrasto ≥ 4.5:1, bersagli da 44 px con
  puntatore grossolano, supporto a `prefers-contrast: more` e a
  `prefers-reduced-motion`.
- Componenti dei pacchetti riscritti sui token (`--surface`, `--border`,
  `--accent`, `--warn`, `--radius`) invece di colori fissi.

### CLI, MCP e Agent Skill

- Nuovi metodi: `library.packages.status`, `library.update_package`,
  `library.packages.update_all`, `library.package.outline`; tool MCP
  `library_packages_status`, `library_update_package`,
  `library_packages_update_all`, `library_package_outline` (108 tool totali).
- Il catalogo `library.*`, `library.validate` e le anteprime leggono il manifest
  effettivo (incluso + copia utente), quindi un pacchetto aggiornato si vede
  subito da CLI, MCP e GUI.
- Skill aggiornata: nuova sezione sugli aggiornamenti per pacchetto, ricetta in
  `references/workflows.md`, regola di conferma in `references/security.md`,
  catalogo `references/capabilities.md` rigenerato a mano sulle operazioni
  reali.

### Verifiche eseguite

- `cargo test --lib`: 318 test superati, 0 falliti (5 nuovi sui pacchetti).
- `npm run build`: controllo tipi e build Vite superati.
- CLI: `library.packages.status` su data-dir vuota (9 pacchetti, 0 da
  aggiornare); `library.update_package` su `storie-caa` (10 documenti,
  3,5 MB); versione installata abbassata a mano a `2026.09` → stato
  `aggiornabile` con azione `inclusa`, rifiuto senza `confirm`, successo con
  `confirm: true`; `library.search` ha riletto il pacchetto dalla copia
  dell'utente; `library.package.outline` su `teacch` (30 documenti, 31 pagine).
- MCP: `tools/list` espone i quattro nuovi tool.
- Non verificato: aggiornamento dal repository con rete reale, resa grafica
  delle nuove schermate (non aperte in un browser durante il lavoro).

## Libreria 2026.11 — 2026-11-23

Versione aggiornata di **tutti i pacchetti** della biblioteca: 350 documenti,
973 pagine, 11.763 elementi in nove categorie. Non cambia il codice
dell'applicazione: cambia il materiale incluso nel bundle.

### Novità

- Sistema grafico unico su tutto il catalogo: angoli arrotondati (2,4 mm),
bordi leggeri (0,6–0,9 mm), spaziatura interna 1,4–2,8 mm, margine pagina
  10 mm, gap di griglia 2,4 mm. Spariscono i riquadri squadrati con bordo grigio
  uguale per tutto.
- Un accento per genere, così il tipo di materiale si riconosce a colpo
  d'occhio: comunicazione aumentativa (teal), agende (ciano), supporti
  comportamentali (viola), giochi (ambra), schede didattiche (blu), storie
  sociali (magenta), storie in CAA (indaco), TEACCH (verde), stampabili
  (ardesia).
- Gerarchia didattica costante: intestazione di pagina (fascia piena) →
  sottotitolo → obiettivo (badge) → istruzione (riquadro tinto con bordo
  d'accento) → attività (domanda in grassetto, righe di risposta, caselle) →
  nota per l'adulto (testo attenuato). Nelle pagine con più titoli il primo
  resta intestazione e gli altri diventano titoli di sezione: niente seconde
  fasce piene che appiattivano la gerarchia.
- Colore per classe di parola su liste esplicite (chiave Fitzgerald): persone,
  azioni, descrittori, nomi, parole sociali, negazione e urgenza, navigazione.
  Numeri, lettere e date restano neutri, perché nelle agende e nelle schede di
  matematica il colore di classe non comunica nulla.
- Riquadri senza pittogramma con bordo tratteggiato: si vede che il simbolo
  manca, senza inventarlo.
- Ingrandimento tipografico solo dove il testo entra davvero nello spazio
  (verifica sulle stesse regole di ritorno a capo del renderer): i minimi di
  3,2–4,2 mm si applicano senza spingere testo fuori cornice.
- `accessibility.label` su 11.732 dei 11.763 elementi, prima vuota su tutto il
  catalogo; restano senza nome 31 forme puramente decorative. Le etichette
  derivano da testo → testo parlato → lemma → descrizione del componente
  («Riga per scrivere», «Casella da spuntare», «Dieci caselle per contare»),
  senza contenuti inventati; `large_text` su titoli, obiettivi, istruzioni,
  domande e navigazione.

### Verifiche

- `library.validate`: 350 documenti, 0 errori, 1.600 avvisi (tutti pittogrammi
  ARASAAC assenti dal repository, già presenti prima).
- `dev.library.open` 350/350, `dev.library.preview` 350/350 con SVG rigenerato.
- MCP (`caa-mcp` stdio, accesso in lettura): `library_validate` restituisce lo
  stesso report della CLI.
- Contrasto calcolato: bianco sugli accenti 5,02:1–10,35:1, accenti sui riquadri
  tinti 4,79:1–9,90:1, testo #111111 sulle tinte di classe 15,46:1–17,24:1.
- Controllo visivo su export PNG della prima pagina di otto documenti
  rappresentativi (scheda di italiano, matematica, agenda, storia sociale,
  storia CAA, materiale velcro, tavola AAC): ha portato a correggere la
  classificazione dei numeri e la doppia fascia dei titoli.
- Non verificato: stampa fisica su carta, resa su touchscreen, Windows e Linux.

Lo script `scripts/redesign_library_packages.py` sostituisce
`scripts/redesign_aac_package.py` (rimosso): copre tutte le categorie con
`--category`, `--limit`, `--only`, dry-run predefinito e `--no-preview`.

La versione è identificata dal tag Git `library-2026.11`.

## 0.15.24 — 2026-11-22

### Correzioni

- Percorsi degli asset riparati con il separatore nativo: su Windows non
  restano più percorsi misti (`assets\arasaac/picto.png`) dopo un import da
  un altro sistema operativo; `..` viene ignorato.
- Test della voce con `piper.exe` su Windows e test del runtime llama.cpp
  saltato (dichiarandolo) quando `resources/ai/runtime` è assente: la CI
  Windows non fallisce più per due assunzioni solo macOS.

## 0.15.23 — 2026-11-22

### Novità

- Modello semantico Horizon e voce neurale italiana installati e verificati al
  primo avvio, senza rinvio; voce e suoni attivi per impostazione predefinita.
  Le build di release usano la feature `onnx`.
- Libreria curata: 350 materiali senza duplicati, categorie allineate alla
  tassonomia, 185 specifiche conservate in `templates/archive/` fuori dal
  bundle. Anteprime non incluse: l'editor le ricava dal documento.

### Rimozioni

- Motore di generazione immagini, runtime Python e modelli di diffusione:
  le immagini si importano dai file.
- Provider IA online, chiavi API e dipendenza `keyring`: la chat usa solo un
  modello GGUF locale opzionale e non simula risposte.

### Correzioni

- Lettura tollerante alla codifica (BOM, UTF-16, byte non validi) per documenti,
  manifest, specifiche e file importati: niente più «stream did not contain
  valid UTF-8» su Windows.
- Download e installazione senza finestre console su Windows.
- Miniature delle pagine ricavate dagli elementi locali, senza riquadri vuoti.
- TUTTO MAIUSCOLE esteso all'editor universale.
- Pannello laterale sempre ancorato; preferenze «overlay» migrate in «docked».
- Reranking Horizon indipendente dal modello GGUF facoltativo.

## 0.15.22 — 2026-11-22

### Correzioni

- **Pittogramma bloccato sulla parola sbagliata.** Scrivendo «casa è bella» e
  poi sostituendo la frase con «famiglia felice», il primo pittogramma resta
  ora legato alla parola e non più alla posizione. Le scelte memorizzate
  registrano la superficie della parola; i suggerimenti automatici Horizon non
  creano più override bloccati. Le scelte manuali restano valide per la stessa
  parola e non vengono applicate a una parola diversa.
- **Modello di diffusione su Windows.** Il runtime immagini cerca anche
  `py -3`, `python` e `python3`, non solo `python3`: l'installazione non
  dichiara più Python assente quando il comando è `python`.

### Interfaccia touch

- La modalità touch è attiva per impostazione predefinita; rimosse le opzioni
  «Modalità tocco» e «Controlli smartboard e tastiera a schermo».
- Il pulsante **Controlli** resta sempre in sovraimpressione durante l'uso.
  Dal pannello si regola la dimensione del testo (10–32 px) e si attiva
  **TUTTO MAIUSCOLE**; il controllo duplicato è stato tolto dalle impostazioni.
- Il pannello continua a offrire tastiera a schermo, spazio, cancellazione,
  invio, annulla/ripeti e ascolto. Non compare in stampa.

### Modelli

- Rimosso il modello Qwen2.5-0.5B-Instruct dal pacchetto e dal catalogo. Il
  runtime llama.cpp resta incluso; i modelli 1.5B, 3B e SmolLM2 1.7B si
  scaricano o si importano su richiesta.

## 0.15.21 — 2026-11-20

Le versioni 0.15.11–0.15.20 sono documentate nei file
`docs/RELEASE_0_15_*.md`.

### Correzioni

- **Pittogrammi espliciti durante la scrittura.** Scrivendo «pap» (prima di
  «papà») non compare più il pittogramma «pap test» quando i contenuti
  espliciti sono disattivati. L'import automatico ARASAAC accetta solo un
  titolo che corrisponde davvero alla parola; una migrazione nasconde gli
  import automatici sbagliati già presenti, senza cancellare gli asset;
  l'editor universale applica il filtro anche ai token già salvati.
- **Pittogrammi bloccati.** La rianalisi non sostituisce più un simbolo
  bloccato: `unit_state()` propaga anche il flag `locked` e il motore lo
  rispetta prima di ogni rivalutazione automatica.

### Motore decisionale

- Nuovo motore decisionale locale per disambiguazione, intenzione, categoria,
  board, emozione, azione, layout e obiettivo.
- I suggerimenti Horizon vengono applicati direttamente nell'editor
  principale, in CaaEditor e nel compositore di frasi dell'editor universale,
  senza soglia di confidenza.
- Corpus italiano di 649 casi e calibrazione versionata. Il runtime ONNX è
  incluso nella build di release e collegato staticamente (nessuna libreria
  esterna da installare); i pesi del modello si installano separatamente dal
  Gestore pacchetti.
- CLI e MCP espongono i comandi `decision.*`.

### Libreria e sviluppo

- Modalità sviluppatore della libreria: browser dei pacchetti, anteprima,
  modifica, sostituzione, aggiunta ed eliminazione, con aggiornamento in tempo
  reale.
- Libreria arricchita con materiale v2, dizionario v8 e catalogo
  pre-indicizzato; 535 documenti validati con 0 errori.
- Nuovi comandi CLI/MCP per la libreria di sviluppo.

### Limiti dichiarati

- I pesi del modello ONNX (268 MB) non sono inclusi nel bundle: si installano
  a parte dal Gestore pacchetti. Il runtime ONNX è incluso e collegato
  staticamente.
- Windows e Linux sono compilati dal workflow ma non eseguiti su hardware
  reale in questa sessione.

## 0.15.10 — 2026-11-09

### Pannello e selezione

- Il simbolo in uso è sempre il primo nel pannello, con badge «in uso».
- Clic sui chip gestito al pointerdown e scelta del chip più vicino in caso di sovrapposizione.
- Temi Araword e Pastello anche nel selettore rapido del Ribbon.
- Coda del fumetto visibile nell'editor; comandi duplicati rimossi.

## 0.15.9 — 2026-11-09

### Schede illustrate e temi

- Elemento Fumetto con coda e testo in PDF/HTML/DOCX/PPTX.
- Immagini ancorate alla parola o libere sulla pagina; comandi Ribbon.
- Tema Araword e tema Pastello; preset in Impostazioni.

## 0.15.8 — 2026-11-09

### Ricerca e menu

- Alternative online automatiche complete anche per la selezione; ricerca manuale dello stesso
  termine disattivata.
- Scelta dell'ambito nei risultati manuali: parola, progetto, tutti i documenti.
- Menu contestuale chiudibile con clic a vuoto/Esc.

## 0.15.7 — 2026-11-09

### Pannello

- Azzeramento immediato delle alternative della parola precedente quando cambia la selezione o
  dopo «Cambia testo».

## 0.15.6 — 2026-11-09

### Sincronizzazione, selezione, immagini

- Pannello Simbolo sincronizzato anche dopo una scelta dal pannello (guardia selezione corretta).
- Ricerca Global Symbols automatica anche per la selezione, senza pulsanti.
- Global Symbols automatico non blocca più il pittogramma.
- Menu contestuale arricchito; immagini ancorate o svincolate; ritocchi grafici.
- Test selezione estesi a righe multiple, selezione inversa, spazi finali e caratteri fuori BMP.

## 0.15.5 — 2026-11-08

### Pannello reattivo

- La ricerca manuale in volo non riapre più i risultati vecchi su una nuova selezione.
- Rimosso il pulsante «Alternative»; il ritorno alla griglia è automatico.
- Affinità e ricerca inglese ripartono a ogni cambio di parola/pittogramma.

## 0.15.4 — 2026-11-08

### Pannello, selezione e ricerca

- Clic diretto sui pittogrammi nel testo anche su Windows (z-index e stopPropagation).
- Rimossi i pulsanti di ricerca online/affinità dal Ribbon; ricerca manuale unita ai risultati
  online nello stesso elenco.
- Wikimedia disattivato.
- Ribbon Pittogrammi: «Cambia testo» mantiene e blocca il pittogramma.
- Alternative aggiornate a ogni cambio di selezione.

## 0.15.3 — 2026-11-08

### Attribuzione automatica

- Pipeline locale → ARASAAC online → sinonimi italiani → Global Symbols → sinonimi inglesi, in
  background e senza pulsanti di ricerca online.
- Scelta/import sempre locale e verifica del file prima dell'applicazione.
- Pannello Simbolo ordinato con la stessa priorità e fonte visibile.

## 0.15.2 — 2026-11-08

### Windows

- Corretto lo sfarfallio del Ribbon quando i gruppi non entrano in orizzontale: misure
  memorizzate, nessun reset a tutti i gruppi durante il ridimensionamento, isteresi sulle soglie
  compatta/nascosta.

## 0.15.1 — 2026-11-08

### Editor unico e stampa

- Un solo editor (UniversalEditor) con pagina di testo CAA incorporata, Ribbon unico e scheda
  Documento nella barra laterale; miniature reali, pannello pagine minimizzabile, zoom con
  Ctrl/⌘+rotella e pinch, formato foglio in mm, righello per i margini.
- Stampa PDF valida generata dal renderer reale e aperta nel visualizzatore di sistema.
- TUTTO MAIUSCOLE applicato anche alla pagina di testo dell'editor unificato.

### Pittogrammi

- ARASAAC e immagini importate usano **PNG diretti**, senza wrapper o conversioni in SVG; i
  pittogrammi mancanti si scaricano on demand in `assets/arasaac` con `symbol.hydrate` /
  `hydrate_symbols` e compaiono in editor, alternative e stampa.
- Import dalla scheda Simbolo per PNG, JPEG, WebP, GIF, BMP, TIFF, ICO, AVIF e SVG.
- Sinonimi e concetti affini proposti dal modello locale in background (priorità bassa), con
  ricerca delle forme base e badge «IA affine».
- Ricerca inglese automatica su **Global Symbols**, con badge `EN`; i symbolset ARASAAC sono
  esclusi perché duplicano il catalogo italiano.
- Barra laterale senza sfarfallio (debounce, cache per parola e miniature).

### Installer

- macOS arm64 e Windows x64; Windows usa la feature `custom-protocol` e include runtime
  llama.cpp Windows + modello. Riparazione automatica dei percorsi IA dopo lo spostamento del
  progetto.

## 0.14.0 — 2026-11-07

### Libreria, ricerca e storie

- Libreria organizzata con categorie, sottocategorie, ricerca per sinonimi, filtri, preferiti,
  recenti, documenti personali e anteprime reali generate dallo stesso renderer.
- 181 modelli nuovi validati (12 piloti + 56 + 56 + 57 del quarto lotto); 511 documenti totali,
  0 errori di validazione. Corrette 45 schede senza esercizio, 45 senza soluzioni, 30 storie di
  una pagina e 125 titoli duplicati.
- Griglie con area contenuto, origini, pesi di righe/colonne; testo SVG con a capo; componenti
  didattici nativi (righe, caselle, dieci frame, linee dei numeri, token slot).
- Pannello unico **Simbolo** con ricerca italiana e inglese. La traduzione usa un glossario
  deterministico e, per gli altri termini, il modello locale; se il modello non risponde, la
  ricerca continua con il termine originale.
- Risultati di ricerca divisi in pertinenti e altri; l'interruttore **Mostra i simboli espliciti**
  nasconde anche alternative, risultati di ricerca e risultati online.
- Ricerca online federata: ARASAAC, Global Symbols, Wikimedia e Openverse vengono interrogati
  tutti; non ci si ferma al primo provider.
- **Story Studio**: storie multipagina in CAA con scene vettoriali modificabili, layout immagine
  sopra/sotto/sinistra/destra, striscia di pittogrammi, navigazione e pagina finale. CLI:
  `caa-cli story create|validate|render|package`.
- Il backend immagini attivo è vettoriale/offline; i modelli diffusion locali e online non sono
  dichiarati disponibili senza download, caricamento e benchmark verificati.

### Profili, assegnazioni e controllo utenti

- Ogni profilo può ricevere uno qualunque dei 330 documenti della biblioteca
  (template, schede, sistemi comunicativi) e nella schermata Utilizzatore vede
  solo quelli assegnati.
- Gestione utenti con ricerca tra i materiali, conteggio degli assegnati,
  creazione/modifica/eliminazione profili, cambio profilo predefinito e PIN
  dell'Area Creator.
- Nuova scheda **Utenti** nell'Area Creator con «Gestione utenti», «PIN Area
  Creator» e «Torna all'Utilizzatore».
- «Torna all'Utilizzatore» chiude sempre l'eventuale documento aperto e riporta
  alla schermata del profilo attivo.
- Il cambio di profilo predefinito aggiorna subito il profilo attivo, non solo
  il database.

### Contrasto, schermo intero e layout

- «Alto contrasto» ora è un interruttore: la seconda pressione ripristina il
  tema chiaro e i colori dei bordi. In Visualizza è disponibile il selettore
  Chiaro/Scuro/Alto contrasto.
- Aggiunti i permessi Tauri `allow-set-fullscreen` e `allow-is-fullscreen`:
  lo schermo intero non viene più rifiutato.
- Righello anche nel word processor, attivabile da Layout → Pagina.

### Stampa, comunicatore e impostazioni

- Stampa nativa tramite `WebviewWindow::print()`: il pulsante del generatore,
  il foglio libero (`Progetto libero`) e il comando di stampa non dipendono più
  da `window.print()`, che nel WebView poteva non aprire nulla.
- Comunicatore con due modalità: **Componi frase** (accumula e poi «Parla
  frase») e **Tocca per parlare** (pronuncia immediatamente il simbolo). Anche
  il player delle tabelle non aggiunge più la parola alla frase in modalità
  tocco.
- Rimosso il pannello Impostazioni dalla barra laterale; le impostazioni si
  aprono dal pulsante ⚙ nella barra superiore.
- Rimosso il controllo «Didascalie visibili»: le didascalie compaiono
  automaticamente quando il bordo è «Immagine e testo», «Separato» o
  «Divisore», oppure in modalità «Simboli con didascalia sotto».

### Editor visuale: pagine, righello e ancoraggio

- Barra delle miniature richiudibile.
- Righello attivabile dall'editor, con margini trascinabili e anteprima.
- Guide magnetiche durante il trascinamento (margini, centro, bordi degli
  altri elementi).
- Cella di griglia svincolabile: diventa un elemento libero trascinabile.
- Menu di ancoraggio: in linea, davanti al testo, dietro al testo (livello z).
- Nei documenti a flusso, gli elementi che superano il margine inferiore
  vengono spostati automaticamente in una nuova pagina.

### Blocco dell'analisi risolto

- Corretto un deadlock in `svg_for`: la cache SVG veniva richiesta due volte
  quando un pittogramma aveva un file non leggibile. L'analisi restava su
  «Analisi in corso» e nessun simbolo veniva mostrato.
- I percorsi degli asset vengono riallineati alla cartella risorse corrente
  all'avvio: un database creato da una vecchia installazione (o da `/Applications`)
  non lascia più i pittogrammi su file inaccessibili.
- Aggiunto un test di regressione: una parola fuori lessico con simbolo esatto
  nel catalogo locale viene simbolizzata senza bloccarsi.

### Inserimento automatico dei pittogrammi ARASAAC

- Le parole minuscole senza simbolo vengono cercate su ARASAAC dopo l'analisi,
  scaricate come copia offline e inserite nella striscia CAA mentre si scrive.
- L'inserimento avviene in background, senza bloccare la digitazione; ogni
  parola viene tentata una sola volta per sessione.
- La rianalisi riconosce i simboli appena salvati per etichetta esatta, anche
  per parole fuori lessico: prima il pittogramma spariva al passaggio
  successivo.
- Nuova impostazione «Inserisci i pittogrammi ARASAAC mentre scrivi», attiva
  per default; «Disattivata» ferma ogni richiesta di rete.
- Nomi propri con maiuscola, frasi, numeri, email e URL non vengono inviati
  automaticamente; i simboli personali e le scelte manuali restano prioritari.

### Ricerca online ripristinata

- La ricerca esplicita di una parola nuova non viene più scartata: il filtro
  del lessico conserva l'input originale e invia solo la parola pulita. Prima
  filtrava una lista già vuota, quindi molte ricerche non contattavano le API.
- I risultati ARASAAC non vengono più eliminati quando `aac` è `false`: quel
  campo non indica l'idoneità CAA e tagliava quasi tutti i pittogrammi validi,
  facendo ripiegare sulle fotografie di Wikimedia.
- Le miniature ARASAAC usano il formato `_300.png`, l'unico realmente
  disponibile; `_100.png` restituisce 404 e lasciava i riquadri vuoti.
- La cache online è versionata: i risultati vuoti o le fotografie salvate dalla
  versione precedente non vengono riusati per 24 ore.
- Le chiamate di ricerca, anteprima e salvataggio non bloccano più il thread
  dell'interfaccia.
- Con «Suggerisci automaticamente nel pannello» i risultati vengono caricati
  appena si seleziona un'unità senza simbolo, senza dover premere il pulsante.

Le release non sono state rigenerate: questi cambiamenti sono nel sorgente e
saranno inclusi nella prossima build richiesta.

## 0.13.0 — 2026-11-07

### DOCX e PPTX modificabili per singolo elemento

- **DOCX**: le pagine libere e a griglia usano caselle di testo e immagini
  ancorate alle coordinate reali; il testo resta testo Word, i pittogrammi
  restano immagini selezionabili e le griglie a flusso diventano tabelle Word.
- **PPTX**: ogni elemento diventa una forma di testo o un'immagine indipendente;
  le celle delle griglie sono forme separate, con sfondo, bordo, colore e
  rotazione conservati.
- Le coordinate DOCX usano i twip corretti (`wp:posOffset`), non gli EMU usati
  per le dimensioni; il tema PPTX rispetta la matrice di stili richiesta.
- Resta dichiarato che azioni e collegamenti del player non hanno equivalente
  in Word/PowerPoint: per la versione completa resta `.caadoc`.

### Sintesi vocale silenziosa durante la scrittura

- La lettura automatica di parola o frase non mostra più il messaggio
  «attiva la sintesi vocale» a ogni carattere: le chiamate automatiche sono
  silenziose, mentre i pulsanti espliciti continuano a spiegare lo stato.
- La voce resta disattivata per default.

### Verifiche

- DOCX/PPTX aperti con **python-docx 1.2.0** e **python-pptx 1.0.2**;
  `textutil` estrae il testo reale dal DOCX; `unzip -t` e `file` confermano
  l'integrità. La resa visiva in Word/PowerPoint non è stata provata perché
  non sono installati su questa macchina.

## 0.12.0 — 2026-11-07

- Testo modificabile direttamente nell'editor universale: doppio clic/focus sulla
  didascalia di un elemento o di una cella, invio conferma, Esc annulla.
- Celle della griglia modificabili inline, oltre al pannello proprietà.
- Ultime rifiniture ai default prudenti e ai repertori via API della 0.11.
- Documentazione e audit allineati.

## 0.11.0 — 2026-11-07

### Librerie tramite API pubbliche

- I repertori completi non sono più duplicati nell'installer: resta il pacchetto
  `core` per l'offline, mentre ARASAAC/Wikimedia e provider aggiuntivi vengono
  interrogati via API pubblica quando servono.
- I risultati scelti vengono scaricati e salvati come copia offline con autore,
  licenza, URL della fonte e vincoli.
- Nuovo provider personalizzato configurabile (nome, ID, URL con `{query}`,
  attivo/disattivo) e contratti JSON documentati; download solo HTTPS pubblico,
  con blocco di localhost/IP privati.
- La ricerca del pittogramma nell'editor universale usa prima la libreria locale
  e, se vuota, propone i risultati delle API pubbliche.
- Le 330 risorse della biblioteca restano autonome: i pittogrammi usati sono
  incorporati nei documenti.

### Default prudenti

- **Sintesi vocale disattivata** per default, sia nell'interfaccia sia nel
  comando backend; si attiva da Impostazioni → Accessibilità.
- **Profilo prestazionale «Risparmio risorse»** per default (debounce 420/1200
  ms, modello locale 1 thread, contesto 512, timeout 4 s).
- I nuovi profili Utilizzatore non includono la voce tra le funzioni predefinite.

### Completamenti

- Griglie con unione/divisione celle, dimensioni per riga/colonna e span.
- Esportazione DOCX e PPTX (pagine/diapositive come immagini, perdita dichiarata
  della modifica per singolo elemento); PDF multipagina e PNG prima pagina.
- Provider IA online configurabile con chiave nel portachiavi del sistema
  operativo, consenso esplicito e test di connessione.
- Report della biblioteca con conteggio/esempi di pittogrammi mancanti.
- Audit aggiornato.

### Limiti dichiarati

- DOCX/PPTX sono visivamente fedeli ma non modificabili elemento per elemento;
  `.caadoc` resta il formato di riferimento.
- Senza rete e senza cache, i simboli fuori dal pacchetto `core` non sono
  disponibili: la ricerca online è esplicita e non blocca la scrittura.
- Provider online: solo endpoint compatibili con chat completions OpenAI;
  nessun invio automatico di documenti o dati personali.
- Windows compilato in modo incrociato ma non eseguito; Linux non compilato.

## 0.10.0 — 2026-11-07

### Griglie reali

- Il comando **Griglia** chiede righe e colonne e crea davvero `righe × colonne`
  celle (4×5 = 20), con ID stabili.
- Aggiunta/rimozione di righe e colonne con conservazione del contenuto;
  ridimensionamento della griglia; svuotamento celle; modifica di testo, voce,
  pittogramma, azione e ordine delle singole celle.
- Test dedicato `grid_4_by_5_creates_twenty_real_cells`.

### PDF, PNG e stampa

- Nuovo esportatore PDF multipagina (`export/universal_pdf.rs`): rasterizza le
  pagine dal rendering canonico con resvg e produce un PDF valido, con pittogrammi,
  testi, bordi, colori e formato pagina.
- Caricamento dei font di sistema: senza di essi i testi sparivano dal PDF.
- Correzione degli attributi SVG duplicati dei pittogrammi ARASAAC.
- PNG della prima pagina con lo stesso renderer.
- Stampa tramite HTML server-side di tutte le pagine e dialogo di sistema.
- Test di esportazione su documenti reali della biblioteca.

### Player e associazione file

- Associazioni `.caadoc` e `.caaplay` nel bundle; gestione di
  `RunEvent::Opened` su macOS e del percorso passato all'avvio (`PendingOpen`).
- Apertura diretta in modalità Player; menu minimale con Apri, Importa,
  Modifica, Stampa, Schermo intero, Home pagina, Esci.
- Importazione come copia modificabile nella biblioteca dell'utente, senza
  sovrascrivere l'originale.
- `.caaplay` è una copia dello stesso contenitore canonico, non un formato
  alternativo incompatibile.

### Pulizia e audit

- Rimosso il simbolo personale di prova `custom.cane.cdefa9e7` dal database
  locale (backup conservato); i repertori ARASAAC/core non sono stati modificati.
- Nuovo `docs/AUDIT_0_10.md` con problema, file, causa, gravità, soluzione,
  test e stato.
- Confermata la separazione tra repertori di pittogrammi e documenti della
  biblioteca.

### Limiti dichiarati

- Unione/divisione di celle e ridimensionamento per singola cella non sono
  ancora completi.
- DOCX e PPTX non sono esportati; PNG è solo prima pagina, PDF è multipagina.
- Il testo nell'editor universale si modifica dal pannello proprietà, non inline.
- La stampa è verificata come HTML generato, non con una finestra nativa reale.
- Windows compilato in modo incrociato ma non eseguito; Linux non compilato.

## 0.9.0 — 2026-11-06

### CAA Universal Document Engine

- Un solo modello documentale (`universal.rs`) per Word Processor, presentazioni,
  tabelle comunicative, agende, storie sociali, sequenze, materiali didattici,
  sistemi comunicativi, Creator, Utilizzatore e CLI.
- Pagine `flow` (documento), `absolute` (presentazione) e `grid` (tabelle),
  anche miste nello stesso documento; elementi con posizione, dimensione,
  rotazione, livello, visibilità, blocco, opacità, stile, gruppi, celle,
  collegamenti e azioni.
- Comandi tipizzati e transazionali: pagine, elementi, posizione, dimensione,
  stile, simbolo, testo, azioni, collegamenti, gruppi, griglie, conversione
  layout. La stessa transazione è usata da GUI, CLI, generatore e test.
- Rendering deterministico condiviso (millimetri) per editor, anteprima, SVG,
  HTML interattivo e CLI; migrazione automatica dei vecchi layout.
- `.caadoc` v3: `universal` accanto a testo/layout legacy; i file v1/v2 si
  aprono e vengono migrati senza perdere simboli o azioni.

### Editor universale

- Nuovo `UniversalEditor.svelte`: pagine con miniature, aggiunta/duplicazione/
  eliminazione/riordino/rinomina, pagina iniziale, layout di pagina,
  selezione multipla, trascinamento, ridimensionamento, rotazione, livelli,
  blocco/visibilità, gruppi, proprietà contestuali.
- Pannello proprietà per testo, voce, posizione, dimensione, rotazione, colori,
  bordi, spessore, livello, azione, pagina collegata, celle e simboli.
- Ricerca e sostituzione del pittogramma anche dentro le celle; azioni cella
  modificabili; riordino delle celle.
- Modalità Anteprima/Utilizzatore sullo stesso documento: navigazione per ID
  stabile, torna indietro, home, componi frase, pronuncia, svuota.
- Apertura dei 300 modelli e dei 30 sistemi dalla stessa vista; l'Utilizzatore
  usa gli stessi file in sola lettura, senza renderer o copie separate.

### CLI e pipeline della biblioteca

- Nuovi comandi `caa-cli document|page|element|board|template`:
  creazione, validazione, ispezione, migrazione, rendering, export,
  aggiunta/rimozione/riordino pagine, aggiunta/aggiornamento/rimozione elementi,
  creazione/collegamento/validazione tabelle, build/validate/preview/package/
  build-all dei modelli.
- Specifiche sorgente versionate in `templates/sources/` (300 template + 30
  sistemi) generate dal contenuto originale con
  `scripts/generate_universal_sources.py`.
- `caa-cli template build-all` genera documenti nativi, anteprime SVG, manifest
  e report; non pubblica modelli invalidi.
- Report reale: 300 template previsti/costruiti, 30 sistemi previsti/costruiti,
  330 validi e modificabili, 0 falliti.
- Test di round-trip su tutti i 330 documenti: caricamento, validazione,
  rendering, modifica di testo/posizione/dimensione, salvataggio e riapertura.

### Integrazione

- I modelli aperti dalla home o dallo Studio diventano documenti universali;
  il piano dello Studio e il generatore neurale producono lo stesso formato.
- Esportazione HTML interattiva e SVG; la stampa/PDF usa il dialogo di sistema.
- Il foglio libero e il comunicatore della 0.8.0 restano disponibili, ma la
  nuova pipeline usa il documento universale.

### Limiti dichiarati

- DOCX/PPTX/PNG non sono ancora esportati dal documento universale; HTML, SVG,
  PDF di sistema e `.caadoc` sono operativi.
- Non sono implementati intestazioni/piè di pagina, numerazione automatica,
  guide magnetiche e snap avanzati.
- Windows è compilato in modo incrociato ma non eseguito; Linux non compilato.
- La pipeline dei 300 modelli è riproducibile, ma le specifiche sorgente sono
  ricostruzioni strutturali del contenuto originale, non una revisione
  redazionale indipendente.

## 0.8.0 — 2026-11-06

### Comunicatore modificabile

- Il comunicatore dello Studio non è più in sola lettura: una modalità
  **Modifica** permette di cambiare etichetta, testo pronunciato, pittogramma e
  azione di ogni cella, aggiungere o rimuovere celle e creare nuove pagine.
- Azioni tipizzate e validate dal backend: `append`, `speak`, `navigate`,
  `back`, `home`, `clear`. Ogni azione di navigazione deve puntare a una pagina
  esistente; azioni sconosciute vengono rifiutate.
- Pronuncia immediata per cella, categoria/sottopagina come cella con azione
  `navigate`, rimozione di una singola parola dal messaggio.
- Il comunicatore si salva in `.caadoc` con la specifica di layout completa e
  si riapre direttamente nel comunicatore.

### Foglio libero salvabile

- Il foglio libero ha **Salva .caadoc**: titolo, colonne, celle, pittogrammi e
  SVG vengono incorporati in una specifica `free_board`.
- Riaprendo il file si torna al foglio libero con le stesse celle e colonne.
- Le conversioni foglio↔layout sono funzioni pure testate (`freeboard.ts`,
  4 test frontend); il backend conserva la specifica e gli asset.

### Editor Utilizzatore a livelli

- La voce **Scrivo** apre un editor reale, non un segnaposto, con tre livelli:
  - **Livello 1**: solo simboli, grande vocabolario di base e barra della frase.
  - **Livello 2**: scrittura con CAA automatica, tastiera visuale e parole
    frequenti.
  - **Livello 3**: come il livello 2, con grassetto, corsivo, sottolineato e
    annulla.
- Il livello viene dal profilo (`editor_level`); l'editor Utilizzatore non
  espone Ribbon, Studio, import/export o comandi del Creator.
- Il documento si salva in `.caadoc` con asset e preferenze; la voce «Ascolta»
  rispetta la funzionalità `speech` del profilo.
- Nuovo comando `common_symbols` per il vocabolario di base: restituisce solo
  pittogrammi reali del repertorio, mai segnaposto inventati.

### Limiti dichiarati

- Le azioni del comunicatore sono volutamente un insieme chiuso: non eseguono
  codice, URL o comandi di sistema.
- Il livello 1 non consente testo libero per scelta progettuale; il livello 2
  introduce la tastiera visuale.
- Windows resta compilato in modo incrociato ma non eseguito su macchina reale.

## 0.7.0 — 2026-11-06

### Reattività dell'editor

- I comandi pesanti (`symbolize_paragraph`, `refine_paragraph`, `speak`,
  `ai_related_symbols`, `ai_benchmark`, `ai_run_tool`, `run_cli`) non girano più
  sul thread principale: usano `spawn_blocking` e lasciano la digitazione
  indipendente dall'IA.
- Il database e la cache SVG vengono bloccati solo durante la risoluzione
  lessicale, mai durante l'inferenza neurale. Prima una rifinitura da secondi
  impediva ogni altra lettura.
- Ogni analisi ha un identificativo di versione: le risposte superate vengono
  scartate. La rifinitura neurale è annullabile (`cancel_refine`) anche se il
  modello ha già iniziato a generare.
- Coda neurale limitata a 8 richieste, un solo worker di inferenza e contatori
  reali di richieste, annullamenti, risultati obsoleti e tempi.
- Rendering differenziale delle strisce CAA: i chip vengono ricostruiti solo
  quando cambiano davvero; la selezione aggiorna i due paragrafi coinvolti.
- Cache dei nodi SVG con limite LRU: gli stessi pittogrammi non vengono
  riparsati a ogni aggiornamento.
- Debounce adattivo configurabile (analisi e rifinitura), profili
  «Risparmio risorse», «Bilanciato», «Prestazioni elevate» e «Personalizzato».

### Voce

- La sintesi vocale è asincrona, mostra subito lo stato e può essere interrotta
  con «Ferma».
- Mentre la voce legge, il motore non avvia una seconda inferenza pesante.
- I processi audio vengono registrati e terminati alla chiusura: nessun
  processo orfano.

### Semantica

- Rimosso il gruppo di candidati costruito dalla sola somiglianza ortografica o
  dall'indice FTS: «sento» non propone più «sentiero», «bravo» non propone
  «patatas bravas», «non» non propone «nonna».
- Il fallback per parole fuori lessico usa solo ipotesi morfologiche verificate
  e accetta un simbolo soltanto se l'etichetta esatta esiste nel repertorio.
- Tutte le letture di una forma contribuiscono ai concetti: «porta» è sia il
  sostantivo sia il verbo «portare»; il ranking contestuale sceglie.
- Lessico esteso a 127 concetti e 191 lemmi: sentirsi, sentire, bravo/capace,
  nonna, nulla/niente, lingua, sentiero, principessa, governare, gustare.
  Simboli di repertorio collegati per i nuovi concetti.
- Preferenze separate per occorrenza, documento, **profilo**, globale e
  **vocabolario condiviso del Creator**; l'ordine rispetta la disambiguazione.
- Corpus semantico portato a **311 frasi** (314 bersagli): prima scelta
  **100,0% (314/314)**, 0 approssimazioni fuorvianti, 24/24 assenze rilevate,
  16,94 ms per paragrafo. Include i dieci casi obbligatori del capitolato.

### Windows e processi

- Tutti i processi esterni usano `CREATE_NO_WINDOW` su Windows: llama.cpp,
  PowerShell (voce, memoria, riproduzione), curl, Piper, afplay, spd-say e CLI.
- PowerShell viene avviato con `-NonInteractive -WindowStyle Hidden`; non si
  nasconde una finestra già comparsa.
- Il modello condiviso viene riavviato se il processo termina e fermato
  all'uscita; la voce viene interrotta alla chiusura.

### Diagnostica e interfaccia

- Pannello **Diagnostica misurata** nel Creator: latenza input p95, tempo di
  aggiornamento editor, blocchi superiori a 120 ms, CPU/RAM del processo e del
  modello, coda neurale, inferenze, risultati obsoleti, tempi di
  simbolizzazione e stato della voce. I valori sono letti dal sistema, non
  stimati; su Windows la CPU è dichiarata come secondi cumulati.
- Indicatore discreto «Analisi in corso» che non blocca né copre il documento.
- Sidebar: schede sempre visibili (vanno a capo, nessuno scorrimento
  orizzontale), intestazione fissata, corpo scorrevole, larghezza 260–640 px
  rispettata senza minimi che tagliano il contenuto; sotto 720 px il pannello si
  riduce automaticamente alla barra a icone.
- Rifinitura grafica: anello di focus, schede attive, hover, ombre, transizioni
  brevi rispettose di `prefers-reduced-motion`.

### Limiti dichiarati

- Windows è stato controllato in compilazione incrociata (`cargo xwin check`),
  non eseguito su una macchina Windows: l'assenza di console e i tempi non sono
  misurati a runtime.
- macOS Intel e Linux non sono stati ricostruiti in questa sessione; installer
  non firmati e non notarizzati.
- La misura di CPU su Windows è cumulativa (Get-Process), non una percentuale
  istantanea.

## 0.6.0 — 2026-11-06

### CLI e automazione

- Nuovo binario headless `caa-cli`: comandi `info`, `methods`, `call`, `rpc`
  JSONL. Copre simbolizzazione, analisi di testo e `.caadoc`, ricerca e
  affinità, template, layout, import e collezioni, ricerca online, prompt,
  export, voce e strumenti IA (33 metodi).
- Documentazione completa per il coding agent in `docs/AGENT.md`; `AGENTS.md`
  e README aggiornati.
- `default-run = "caa-writer"` mantiene la GUI come binario predefinito.

### Pittogrammi personali

- Import di PNG, JPEG, SVG, WebP, GIF (primo fotogramma), BMP, TIFF, ICO e
  AVIF; HEIC dichiarato non supportato perché il decoder non è incluso.
- Import di singoli file e directory ricorsive, con nome collezione suggerito,
  metadati del percorso, rilevamento duplicati, miniature, annullamento tra i
  blocchi e licenza per simbolo.
- Collezioni personali: rinomina, eliminazione, spostamento, ricerca filtrata;
  i simboli importati entrano in FTS, sinonimi, ricerca e simbolizzazione.
- Priorità ai pittogrammi personali per lo stesso lemma, senza scavalcare le
  scelte manuali.

### Ricerca online

- Provider ARASAAC (prima scelta, API ufficiale, CC BY-NC-SA 4.0) e Wikimedia
  Commons (fallback, licenza dai metadati). Openverse e Global Symbols sono
  elencati ma disattivati finché non vengono verificate API e condizioni.
- Privacy: solo lemmi/concetti noti al lessico, mai la frase completa, email,
  URL, numeri o nomi propri. Cache 24 h, download solo da host autorizzati,
  limite 10 MB, salvataggio offline nella collezione.
- Modalità disattivata / suggerimenti / automatica per l'unità senza simbolo.

### Biblioteca modelli

- 300 modelli in `resources/templates/library/`: 60 tabelle comunicative,
  35 agende, 35 sequenze, 30 storie sociali, 30 TEACCH, 20 ABA, 45 didattici,
  20 emozioni, 15 autonomia, 10 giochi. Ogni modello ha contenuti reali e
  metadati di complessità, pagine, orientamento, stampabile/interattivo.
- Filtri per categoria, tipologia, complessità, celle e uso; apertura di una
  copia nello Studio.

### Modifica con prompt

- Operazioni tipizzate e validate: maiuscole, dimensioni testo/pittogrammi,
  bordi, allineamento, tabelle, righe/colonne, generazione di tabelle.
- Pannello «Modifica con IA» con anteprima, cronologia, applica e annulla.
- Il modello locale propone un piano JSON solo se il parser deterministico non
  capisce; operazioni sconosciute o fuori intervallo vengono rifiutate.

### Interfaccia

- Ribbon senza scorrimento orizzontale: i gruppi che non entrano finiscono nel
  menu «Gruppi (n)» per categoria; nessun gruppo tagliato oltre la finestra.
- Dimensione minima della finestra 800×600.

### Profili Utilizzatore e sistemi comunicativi

- Profili locali (nome, tema, livello editor, funzionalità, voce, accessibilità,
  navigazione) con assegnazione di materiali; nessun dato sanitario richiesto.
- All'avvio, se esiste un profilo attivo, si apre la home Utilizzatore con solo
  i sistemi assegnati e le funzioni abilitate. **Area Creator** è protetta da
  PIN locale opzionale.
- 30 sistemi comunicativi multilivello in `resources/boards/` (241 pagine,
  2.166 celle), con navigazione Home/Indietro, Componi frase, Interagisci al
  tocco, sintesi vocale e indicatori dei pittogrammi approssimativi.
- Gestione utenti nel Creator: creazione/modifica/eliminazione, funzionalità
  granulari, assegnazione e ordinamento dei sistemi, PIN.
- Fallback semantico prudente: quando manca l’etichetta esatta, una radice
  sufficientemente lunga può produrre un pittogramma affine marcato come
  approssimativo; il testo scritto resta invariato.

### Apertura dei modelli nell'editor

- Ogni modello del Visual Resource Studio può essere aperto nell'editor del
  Word Processor con «Apri nell'editor»: titolo e voci diventano paragrafi
  modificabili, con i pittogrammi ricalcolati automaticamente; il modello
  originale non viene sovrascritto.
- Rifinitura grafica generale: anello di focus, tab attive, hover di pulsanti
  e schede, ombre e arrotondamenti coerenti.

### Correzioni

- Applicazione manuale dei pittogrammi anche per parole senza concetto lessicale
  («governa», «mondo»): l'override non viene più scavalcato dalla ricerca per
  etichetta durante la rianalisi.
- Console CLI integrata nella GUI (Strumenti IA → Modello neurale → Console
  CLI), con esecuzione dei metodi e output JSON; il binario è incluso nei
  bundle.
- I 300 modelli sono ora inclusi negli installer (`templates/**/*`, prima
  veniva copiata solo la cartella superiore).

### Installer

- macOS arm64/x64: DMG e `.app.zip` non firmati, avviati localmente (Intel via Rosetta).
- Windows x64: installer NSIS non firmato, verificato staticamente (14.164 file, PE32+
  `caa-writer.exe`, runtime Windows e modello); non eseguito su Windows.
- CLI separata per macOS arm64/x64 e Windows x64. Nessun `.msi`, nessun Linux, nessuna
  pubblicazione GitHub.

### Test

- 178 test Rust, 23 frontend.
- Corpus semantico: 98,11% (208/212), 0 approssimazioni fuorvianti, 20/20
  assenze rilevate.
- Build 0 errori/0 avvisi; CLI release verificata con chiamate reali.

## 0.5.1 — 2026-11-05

### Lettura automatica delle frasi

- La frase veniva cercata durante `keydown`, quando il segno di
  punteggiatura non era ancora nel documento: il testo risultava incompleto e
  veniva scartato. Ora la lettura avviene subito dopo l'inserimento di
  `. ! ? : ;` e usa l'ultima frase chiusa prima del cursore.
- Su Invio si legge l'ultima frase del blocco corrente prima che ProseMirror
  lo divida; non vengono ripetute le frasi precedenti dello stesso paragrafo.
- L'ascolto degli eventi di digitazione è in fase di cattura, così Invio non
  va perso se ProseMirror lo gestisce.
- Se una frase viene chiusa con un segno e subito dopo si preme Invio, non
  viene letta due volte; due frasi uguali digitate di seguito restano due
  letture distinte.
- Estrattori in `src/lib/editor/sentence.ts` con 7 test dedicati
  (`tests/frontend/sentence.test.mjs`).

### Verifica

- Build 0 errori/0 avvisi; 23 test frontend passati.
- Nella finestra Tauri di sviluppo, con «Leggi la frase completata» attivo e
  la pronuncia delle singole parole disattivata, digitando «La sintesi vocale
  legge il testo.» il processo `say` è partito subito dopo il punto ed è
  rimasto attivo per circa 5 secondi.
- La lettura su Invio è coperta dai test di estrazione della frase; la
  pressione sintetica di Invio nel WebView non è risultata affidabile, quindi
  non è dichiarata come prova manuale riuscita.

### Unità semantiche multiparola

- Nuovi concetti e espressioni: computer portatile, sintesi vocale, telefono
  cellulare, carta di credito, mezzi di trasporto, sala da pranzo, macchina
  fotografica, scuola primaria, fare colazione, dare una mano, andare a
  dormire, da sole, non so, essere in grado di, avere bisogno di, prendere in
  giro. Ogni espressione è una sola unità CAA con un solo pittogramma e la
  didascalia è il testo scritto.
- «Computer portatile» usa un nuovo pittogramma originale del pacchetto core
  (`object.laptop`): ARASAAC non ha un simbolo laptop e «portatile» non viene
  più interpretato come telefono.
- I concetti con un simbolo ARASAAC esatto sono legati al pittogramma giusto
  (sintesi vocale, cellulare, carta di credito, mezzi di trasporto, sala da
  pranzo, macchina fotografica, far colazione, prendere in giro, bisogno,
  potere, stare da solo). «Scuola primaria» usa il concetto generale «scuola»
  con la nota dichiarata, perché il simbolo specifico non esiste.
- «Fare colazione» non mostra più il pittogramma di «pranzo»: il concetto è
  `food.breakfast`.
- Comandi **Unisci in un'unica unità CAA** e **Separa unità CAA** nel gruppo
  Gestione della scheda Pittogrammi. Unione e separazione sono transazioni
  ProseMirror: entrano in undo/redo, vengono salvate nel `.caadoc` e
  sopravvivono alla riapertura. La separazione manuale impedisce al motore di
  rifondere automaticamente quella singola occorrenza.

### Altre correzioni

- Apertura di un documento dalla schermata iniziale o dai recenti: il
  contenuto veniva impostato prima che l'editor fosse montato e il documento
  appariva vuoto. Ora si passa alla vista documento e si attende il mount.
- Dopo un'unione, una separazione o un annullamento il pannello si
  risincronizza sull'unità reale invece di mostrare una copia vecchia.
- Build: ProseMirror separato in un chunk dedicato (nessun avviso di dimensione).

### Windows x64

- Installer NSIS `CAA-Writer_0.5.1_windows-x64-setup.exe` (776 MiB) prodotto
  con cross-compilazione sperimentale: `cargo-xwin` 0.23.1, LLVM di Homebrew e
  `makensis`. Include `caa-writer.exe` (PE32+ x86-64), il runtime llama.cpp
  Windows e il modello; 14.163 file.
- Installer non firmato e **non eseguito su Windows**: la verifica è statica
  (contenuto NSIS) più un avvio sotto Wine che si ferma sul bootstrapper
  WebView2, assente in Wine. Nessun `.msi` (WiX richiede Windows).

### Test

- 154 test Rust, 23 frontend.
- Corpus semantico esteso a 212 frasi: prima scelta 98,11% (208/212),
  0 approssimazioni fuorvianti, 20/20 assenze rilevate; restano i 4 casi noti
  su «porta», «monopattino» e «succo».
- Verifica Tauri: «La sintesi vocale legge il testo. Uso un computer
  portatile.» mostra un solo pittogramma per espressione; separazione manuale
  di «sintesi vocale», unione di più parole, undo; salvataggio e riapertura
  conservano la separazione e l'unità laptop.

## 0.5.0 — 2026-11-05

### Ribbon orizzontale

- Il corpo del Ribbon è una fascia orizzontale a altezza fissa (86 px full,
  62 px compatto, 104 px touch): i gruppi non vanno più a capo e non
  sottraggono righe al documento.
- Ogni gruppo mostra i comandi principali; gli altri sono in un menu a
  comparsa «Altri», ancorato al pulsante, con chiusura su Esc/click esterno e
  navigazione da tastiera.
- Scorrimento orizzontale solo quando la larghezza non basta, con pulsanti
  laterali discreti, rotella/trackpad, frecce da tastiera e scrollbar nascosta.
- Stili con selettore compatto; menu di overflow per Appunti, Carattere,
  Paragrafo, Gestione, ecc.
- Modalità completa, compatta e minimizzata; in minimizzato il corpo è
  sovrapposto e non sposta il documento. Restano doppio clic per bloccare,
  `Ctrl/Cmd+F1` e la barra superiore minimizzabile con `Ctrl/Cmd+Shift+F1`.

### Associazioni dei pittogrammi

- Clic su un risultato applica subito il pittogramma; non serve una seconda
  conferma.
- Tre ambiti espliciti, mostrati prima dell'applicazione:
  - solo questa occorrenza (predefinito);
  - tutte le occorrenze equivalenti nel documento, per concetto/lemma, senza
    toccare le associazioni bloccate;
  - preferenza per i documenti futuri, legata al concetto (`concept:<id>`),
    così significati diversi dello stesso lemma non si contaminano.
- La verifica della selezione non blocca più l'applicazione se la rianalisi ha
  sostituito l'oggetto token: l'override per indice viene salvato e applicato
  appena possibile.
- Undo/redo delle associazioni: dopo un'applicazione, `Ctrl/Cmd+Z` annulla e
  `Ctrl/Cmd+Shift+Z` riapplica; un'eventuale modifica del testo riporta
  l'annullamento a ProseMirror. Comandi dedicati nel gruppo Gestione.
- Toast solo dopo il completamento; conferma «Associazione annullata» dopo
  l'undo.

### Animazioni e accessibilità

- Microanimazioni per menu, cambio scheda, pannelli, toast, pulsanti e
  comparsa del pittogramma appena applicato; la digitazione normale non anima
  i chip.
- Preferenza Animazioni complete / ridotte / disattivate; rispetto di
  `prefers-reduced-motion`.
- Suoni di interfaccia facoltativi, lettura della parola premendo spazio o
  Invio e lettura della frase completata (punto, punto e virgola, due punti,
  ritorno a capo), disattivati per default.

### Test

- 152 test Rust (incluso il test delle preferenze legate al concetto).
- 16 test frontend (selezione, workspace, equivalenza delle occorrenze).
- Build 0 errori/0 avvisi.
- Verifica Tauri: applicazione immediata di «comprendere» su «capire», seconda
  occorrenza invariata nell'ambito «solo questa», undo con Cmd+Z; Ribbon
  orizzontale con menu «Altri».
- Verifica mock: menu, overflow, altezza fissa, ambito documento, persistenza.

## 0.4.0 — 2026-11-05

### Workspace adattivo

- Nuovo `WorkspaceLayoutManager` (`src/lib/workspace/layout.ts`): unico stato
  reattivo e persistito con versione (`caa.workspace.v1`).
- Ribbon completo, compatto e minimizzato; in minimizzato il corpo si apre
  sovrapposto al documento e si chiude tornando a scrivere. Doppio clic sulla
  scheda per bloccare/sbloccare, `Ctrl/Cmd+F1` per comprimere, preferenza
  persistita.
- Barra di accesso rapido personalizzabile, con opzione per mostrare solo le
  icone o anche le etichette.
- Pannello laterale ancorato, sovrapposto o ridotto a una barra verticale di
  icone (Alternative, Ricerca, Impostazioni/IA, Studio). Larghezza 260–640 px,
  trascinamento, frecce da tastiera, pulsanti comprimi/ancora e memoria della
  larghezza.
- Su finestre sotto 1100 px il pannello ancorato diventa temporaneamente
  sovrapposto senza cambiare la preferenza; il binario delle icone è
  sovrapposto e non riduce il documento.
- Area documento realmente espandibile: la griglia si ricalcola, il foglio A4
  mantiene le sue dimensioni, zoom e scorrimento vengono conservati.
- Modalità **Concentrazione** distinta dallo schermo intero: nasconde Ribbon e
  pannelli, lascia il documento centrale, mantiene scorciatoie e una barra
  temporanea in alto; si esce con Esc o dal pulsante.
- Preset incorporati: Scrittura, Ricerca pittogrammi, Impaginazione,
  Presentazione, Concentrazione. Preset personalizzati salvabili e riapplicabili.
- `Ctrl/Cmd+Shift+F` attiva/disattiva la concentrazione; lo schermo intero usa
  le API native Tauri.

### Test

- 13 test frontend (selezione + workspace: limiti, persistenza, preset).
- 151 test Rust invariati; build 0 errori/0 avvisi.
- Verifica nel mock: compressione/espansione Ribbon, apertura temporanea,
  doppio clic, pannello a icona, overlay, chiusura con ritorno al documento,
  concentrazione ed Esc, preset, personalizzazione accesso rapido, persistenza
  dopo ricarica.

### Limiti

- I pannelli flottanti liberamente spostabili non sono inclusi in questa
  versione: sono coperti i modi ancorato, sovrapposto e compresso.
- Pannelli flottanti, verifica con screen reader reali e build Windows/Linux
  restano attività aperte.

## 0.3.0 — 2026-11-05

### Interfaccia Ribbon

- Nuova barra superiore a quattro aree: barra del documento, schede, Ribbon dei
  comandi, area di lavoro. Sostituisce la vecchia sequenza piatta di pulsanti.
- Sette schede: Home, Inserisci, Layout, Pittogrammi, Revisione, Strumenti IA,
  Visualizza. I comandi sono raggruppati con etichette e icone Lucide.
- Barra di accesso rapido con Salva, Annulla, Ripristina, Cerca, Ascolta,
  Esporta; personalizzabile e persistita in `localStorage`.
- Modalità Ribbon completo, compatto e nascosto; riduzione automatica sotto i
  1200 px e schede sempre raggiungibili. La modalità touch mostra etichette e
  bersagli più grandi.
- Schede contestuali «Pittogramma» (quando è selezionata una parola) e
  «Tabella» (quando il cursore è in una tabella).
- Comandi realmente operativi: formattazione, elenchi, rientri, interlinea,
  bordi di paragrafo, tabelle, interruzione di pagina, data/ora, Trova e
  sostituisci, conteggio parole, report semantici e di copertura, strumenti IA,
  zoom, pannello, touch, schermo intero, stampa/PDF.
- I comandi non ancora disponibili sono omessi oppure disabilitati con una
  spiegazione (selezione multipla, pronomi, avverbi).

### Editor e formattazione

- Nuovi mark ProseMirror `strike` e `highlight`.
- Attributi di paragrafo per rientro, interlinea, spaziatura, bordo e
  interruzione di pagina, serializzati nel documento.
- Scorciatoie `Ctrl+B/I/U`, `Ctrl+Shift+X`, `Ctrl+A`, `Ctrl+F`, `Ctrl+H`,
  `Ctrl+S`, `Ctrl+Shift+S`, `Ctrl+O`, `Ctrl+N`, `Ctrl+P`.
- Trova e sostituisci con conteggio, precedente/successivo, sostituzione
  singola e globale.
- Copia/taglia/incolla testo e copia/incolla formattazione.
- Layout: formato A4/A5/A3, margini, colore pagina, dimensione e spaziatura dei
  pittogrammi, allineamento, cinque stili di bordo con colore/spessore/stile/
  raggio/padding/sfondo, sei layout predefiniti.
- Didascalie spente per default; il testo digitato resta sotto il pittogramma.

### Dipendenze

- Aggiunto `lucide` (icone SVG, licenza ISC) e rimosso `lucide-svelte`, non
  compatibile con la modalità runes forzata dal progetto.

### Test

- 151 test Rust, 7 test Node della selezione, build 0 errori/0 avvisi.
- Verifica manuale nella finestra Tauri: schede, comandi del corpo, stato
  attivo, barra di accesso rapido, modalità compatta/nascosta, touch e scheda
  contestuale del pittogramma.

## 0.2.0 — 2026-11-05

### Editor e selezione

- **Qualsiasi parola è selezionabile**: clic o selezione nel testo aprono il
  pannello anche quando la parola non ha un pittogramma. Non serve più un chip
  preesistente.
- **Aggiunta di un pittogramma a una parola senza simbolo**: ricerca manuale,
  gruppi di affinità o alternative del repertorio; il simbolo viene applicato
  subito, il testo originale non cambia.
- **Selezione stabile**: prima di applicare una scelta il motore verifica che
  la parola all'indice selezionato sia ancora quella scelta; dopo una
  rianalisi non si applica più il simbolo alla parola sbagliata.
- **Nessuna terza riga**: la didascalia sotto il pittogramma è spenta per
  default. Restano il pittogramma e il testo digitato; l'etichetta originale
  del repertorio vive nei metadati (pannello, tooltip, licenze). La didascalia
  si può riattivare dalle impostazioni.
- **Stili di bordo persistenti**: nessun bordo, solo immagine, immagine e
  testo, bordi separati, bordo con divisore.

### Ricerca semantica

- **Affinità della parola** (`word_affinities`): gruppi esatto, lemma,
  varianti, sinonimi, concetto generale, affini; punteggio, motivo leggibile e
  indicazione di approssimazione; deduplica per simbolo.
- **Parole Fuori lessico**: «principesse» → «principessa» tramite regole non
  ambigue verificate sul repertorio; nessun concetto inventato.
- **Condizionale**: «assaggerei» viene ricondotto ad «assaggiare».
- **Sinonimi e concetti nuovi**: «capire» → «comprendere», «gelati» →
  «gelato», «non so» come espressione di incertezza, «da sole» come
  espressione (non il Sole).
- **Unità multiword**: le espressioni non ereditano più la funzione
  grammaticale della prima parola; «non so» non propaga la negazione al verbo
  successivo.

### Correzioni

- **Bundle macOS**: Tauri 2 colloca `bundle.resources` in
  `Contents/Resources/_up_/resources`; l'app confezionata si chiudeva
  all'avvio perché non trovava il lessico. La risoluzione delle risorse copre
  ora sviluppo, `_up_` e bundle; 3 test dedicati.
- **Seed idempotente**: concetti, lemmi, significati, flessioni e sinonimi non
  vengono duplicati quando un pacchetto viene reimportato.
- **Parser delle risposte neurali**: accetta elenchi su una riga separati da
  punti, punti esclamativi/interrogativi e barre.
- **Processo `llama-server`** fermato all'uscita dell'app.
- **Cache neurale** legata al modello attivo: cambiare GGUF non restituisce
  più risposte del modello precedente.

### Test

- 151 test di libreria Rust, corpus semantico, prestazioni, diagnostica ed esportazioni.
- 7 test Node della mappatura selezione → token (`npm run test:frontend`).
- Verifica manuale nella finestra Tauri: «capire» selezionato dal testo,
  pittogramma «comprendere» applicato, testo invariato, didascalie spente.

### Limiti noti

- Windows, Linux e macOS Intel non sono compilati su questa macchina; le build
  native sono affidate ai runner GitHub Actions.
- Nessuna firma o notarizzazione: mancano certificati.
- La ricerca online di immagini non è inclusa in questa versione.
- La copertura di sinonimi e relazioni dipende dal lessico incluso.
