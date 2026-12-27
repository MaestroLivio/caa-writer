# Firma degli APK Android

CAA Writer distribuisce l'APK Android con una **chiave privata propria**, non con
un certificato a pagamento e senza pubblicazione sul Google Play Store. Android
accetta l'installazione di un APK firmato da una chiave autofirmata: quello che
conta è che **tutte le versioni siano firmate con la stessa chiave**, altrimenti
il sistema rifiuta l'aggiornamento sopra l'app già installata.

Questo documento descrive la chiave, il flusso di build, i secret di GitHub, il
backup e il ripristino. La chiave e le password **non sono nel repository** e non
devono mai entrarci.

## Cosa fa il flusso automatico

Da 0.19.1 lo script di build abilita la feature Rust `onnx` e aggiunge a Gradle
`com.microsoft.onnxruntime:onnxruntime-android:1.23.2`. Dopo la verifica della
firma, `build` controlla la presenza di `libonnxruntime.so` e di `OrtGetApiBase`
per ogni ABI dell'app. Il comando `verify` resta utilizzabile per gli APK storici.
I pesi non sono inclusi. Prima di proporre Horizon, l'app controlla che il
processo sia a 64 bit e che il runtime esponga l'API richiesta da `ort-sys`.

`scripts/android_signing.py` gestisce l'intera catena:

| Passo | Comando | Effetto |
| --- | --- | --- |
| Chiave | `init` | crea una keystore PKCS12 con chiave RSA 4096 bit, validità 10.000 giorni, alias `caa-writer` |
| Configurazione | `prepare` | scrive `signing.properties` e inserisce in `app/build.gradle.kts` il blocco di firma |
| Build | `build` | esegue `tauri android build`, verifica l'APK e lo copia in `dist-release/<versione>/` |
| Verifica | `verify` | controlla firma v1/v2/v3, allineamento a 4 byte e a pagine da 16 KiB, impronta del certificato e SHA-256 |
| Ripiego | `sign` | allinea e firma un APK già compilato senza configurazione Gradle |

Gradle firma l'APK `release` con:

- schema **v2** e **v3** (obbligatori: sono quelli usati da Android 7 e successivi);
- schema **v1** richiesto nella configurazione ma applicato solo quando serve:
  con `minSdk 24` Android non ne ha bisogno e AGP lo omette (verificato:
  `apksigner` riporta `v1=false`, `v2=true`, `v3=true`). Se in futuro la minima
  versione scendesse sotto 24, AGP includerà automaticamente anche v1;
- allineamento `zipalign` a 4 byte e a pagine da **16 KiB**, richiesto dai
  dispositivi Android 15 con page size da 16 KiB.

La verifica confronta anche l'impronta SHA-256 del certificato con
`EXPECTED_CERT_SHA256` in `scripts/android_signing.py`: se un secret o una
keystore diversi firmassero la build, il controllo fallisce invece di produrre un
APK che non potrà aggiornare quello installato.

## La chiave di release attuale

| Campo | Valore |
| --- | --- |
| Algoritmo | RSA 4096 bit, certificato autofirmato SHA384withRSA |
| Alias | `caa-writer` |
| Validità | 10.000 giorni (scadenza 14 aprile 2054) |
| Certificato SHA-256 | `14:D5:7C:11:E0:81:48:A6:69:B3:C9:B8:60:79:12:01:EF:E3:4D:0E:77:CE:12:1F:A2:FE:40:11:3E:24:6F:FF` |
| Keystore locale | `~/.caa-writer/android/caa-writer-release.keystore` |
| Credenziali locali | `~/.caa-writer/android/keystore.env` (permessi `600`) |

L'impronta del certificato è pubblica (viaggia dentro ogni APK); password e
chiave privata no. La scadenza del certificato non impedisce l'installazione, ma
va tenuta a mente: un certificato scaduto può essere rifiutato da versioni future
di Android, quindi la validità è stata scelta ampia.

## Primo setup su una macchina di sviluppo

```bash
# 1. Crea la chiave permanente (una sola volta nella vita del progetto).
#    Se la keystore esiste già il comando si ferma: non la sovrascrive mai.
python3 scripts/android_signing.py init

# 2. Genera il progetto Android (solo se manca) e applica la firma.
npm run tauri android init        # salta se src-tauri/gen/android esiste
python3 scripts/android_signing.py prepare

# 3. Build completa: APK firmato, verificato e copiato in dist-release/.
python3 scripts/android_signing.py build
```

Per limitare la build a una sola architettura (utile per un test rapido):

```bash
python3 scripts/android_signing.py build --target aarch64
```

`tauri android init` rigenera `src-tauri/gen/android`, che è ignorato da Git:
dopo ogni rigenerazione va rieseguito `prepare` (o direttamente `build`), perché
il blocco di firma vive dentro il progetto generato.

## GitHub Actions Secrets

I quattro valori si ricavano dalla keystore locale:

```bash
python3 scripts/android_signing.py export-secret
# stampa ANDROID_KEYSTORE_BASE64, ANDROID_KEYSTORE_PASSWORD,
# ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD
```

Vanno salvati come secret del repository (Settings → Secrets and variables →
Actions) con questi nomi esatti:

| Secret | Contenuto |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | keystore PKCS12 codificata in base64 |
| `ANDROID_KEYSTORE_PASSWORD` | password della keystore |
| `ANDROID_KEY_ALIAS` | `caa-writer` |
| `ANDROID_KEY_PASSWORD` | password della chiave (uguale alla precedente con PKCS12) |

Con `gh`:

```bash
gh secret set ANDROID_KEYSTORE_BASE64 < <(python3 -c "import base64,sys;print(base64.b64encode(open(sys.argv[1],'rb').read()).decode())" ~/.caa-writer/android/caa-writer-release.keystore)
gh secret set ANDROID_KEYSTORE_PASSWORD
gh secret set ANDROID_KEY_ALIAS
gh secret set ANDROID_KEY_PASSWORD
```

In CI la keystore viene decodificata in `src-tauri/gen/android/.signing/`, che è
ignorato da Git e cancellato insieme al runner. Nessun segreto viene scritto
nell'APK: la chiave privata serve solo a firmare, il certificato pubblico è
incorporato come in qualunque app Android.

## Dischi exFAT e cartelle condivise

Se il repository sta su un disco exFAT o su una cartella condivisa, macOS crea
accanto ai file generati dei sidecar `._*` (AppleDouble). Gradle li legge come
classi o risorse e la build fallisce, per esempio:

```
> Compilation failed to complete, origin: .../._Logger.class
```

`scripts/android_signing.py` elimina i sidecar prima della build e la
configurazione Gradle generata li cancella anche prima di R8 e
dell'impacchettamento (`minify*`, `package*`, `assemble*`). In alternativa si
può lavorare su un percorso APFS, dove il problema non si presenta.

## Risorse del motore dentro l'APK

Il motore usa `std::fs` e non può leggere gli asset dello ZIP dell'APK
direttamente: al primo avvio le risorse vengono estratte in
`<dati app>/bundled-resources/<versione>` (`src-tauri/src/android_resources.rs`).

Le risorse sono **asset dell'APK**, una sola copia per tutte le ABI:

- Gradle le copia con il task `caaCopyEngineResources` (dichiarato alla Variant
  API come cartella generata), filtrando `resources/` del repository su
  `dictionaries`, `symbol-packs/core`, `templates`, `boards`,
  `library/templates`, `library/boards` e `library/manifest.json`: 777 file,
  147,6 MB. Il resto di `resources/` (catalogo ARASAAC di sviluppo, voce,
  runtime IA) resta fuori dall'APK.
- Il motore Rust trova il percorso dell'APK leggendo `/proc/self/maps`
  (`extractNativeLibs=false`: la libreria nativa è mappata dallo ZIP) e legge
  gli asset con la libreria `zip`, senza JNI. Se un'installazione da App Bundle
  mette la libreria in un APK di split, si usa l'APK che contiene davvero
  `assets/dictionaries/it-core.json`.
- Un'estrazione viene riusata solo se il marcatore `.complete` della versione e
  i tre file richiesti esistono; altrimenti viene rifatta in una cartella di
  staging e rinominata solo a fine lavoro.

Prima le stesse risorse erano incorporate con `include_bytes!` nella libreria
nativa: l'archivio veniva duplicato per ognuna delle quattro ABI e l'APK
universale arrivava a 675 MB. Le risorse finiscono sotto `assets/` senza
prefisso aggiuntivo (`assets/dictionaries/…`, `assets/library/…`): è lo stesso
percorso che legge il motore. `scripts/android_signing.py verify` controlla che
i tre file richiesti siano davvero nell'APK e stampa numero e peso delle risorse
incluse insieme alle ABI presenti.

## Dove finisce l'APK

- Locale: `dist-release/<versione>/CAA-Writer_<versione>_android-universal.apk`
  con `SHA256SUMS-android.txt`.
- CI: artefatto `caa-writer-android` (workflow `build`) e allegato alla GitHub
  Release insieme agli installer desktop (workflow `release`).

Il job `publish` di `release.yml` rifiuta la pubblicazione se l'APK manca, se
compare un file `*unsigned*` o se il checksum non corrisponde: in una release
GitHub possono entrare solo APK firmati e già verificati.

## Installazione su un dispositivo

Non serve root, ADB o una firma manuale: si scarica l'APK firmato e lo si apre.

1. Trasferire l'APK sul dispositivo (cavo, cloud personale o download diretto).
2. Aprire il file; se richiesto, consentire l'installazione da quella sorgente
   («Installa app sconosciute» per il browser o il file manager).
3. Confermare l'installazione. Gli aggiornamenti successivi si installano sopra
   l'app esistente perché la chiave è la stessa.

Su ChromeOS l'APK si installa in una macchina Android (ARC) con lo stesso
procedimento; serve un dispositivo che consenta l'installazione di app esterne.

## Verifica manuale di un APK

```bash
python3 scripts/android_signing.py verify --apk percorso/CAA-Writer_0.17.0_android-universal.apk
```

Oppure con gli strumenti dell'SDK:

```bash
"$ANDROID_HOME/build-tools/37.0.0/apksigner" verify --verbose --print-certs app.apk
"$ANDROID_HOME/build-tools/37.0.0/zipalign" -c -P 16 -v 4 app.apk
shasum -a 256 app.apk
```

L'output deve riportare `Verifies`, `v2 scheme: true`, `v3 scheme: true` e
l'impronta del certificato sopra. `v1 scheme: false` è atteso con `minSdk 24`;
diventerebbe `true` solo abbassando la minima versione Android supportata.

## Backup della chiave privata

Senza la chiave non si possono firmare aggiornamenti installabili sopra l'app
già distribuita: gli utenti dovrebbero disinstallare (perdendo i dati locali) e
reinstallare. Il backup è quindi obbligatorio, non facoltativo.

Contenuto da proteggere:

- `~/.caa-writer/android/caa-writer-release.keystore`
- `~/.caa-writer/android/keystore.env` (password e alias)

Archivio cifrato (AES-256, password scelta da te):

```bash
mkdir -p ~/Backups/caa-writer
tar -czf - -C "$HOME" .caa-writer/android \
  | openssl enc -aes-256-cbc -pbkdf2 -iter 200000 \
      -out ~/Backups/caa-writer/android-signing-$(date +%Y%m%d).enc.tar.gz
```

Conservare **due copie in luoghi diversi** (per esempio un disco esterno e un
archivio cifrato nel gestore di password o in un cloud personale). Annotare a
parte la password dell'archivio: senza di essa il backup è inutile.

Verifica che il backup sia leggibile prima di considerarlo valido:

```bash
openssl enc -d -aes-256-cbc -pbkdf2 -iter 200000 \
  -in ~/Backups/caa-writer/android-signing-AAAAmmgg.enc.tar.gz \
  | tar -tzf - | head
```

## Ripristino

```bash
mkdir -p ~/.caa-writer
openssl enc -d -aes-256-cbc -pbkdf2 -iter 200000 \
  -in ~/Backups/caa-writer/android-signing-AAAAmmgg.enc.tar.gz \
  | tar -xzf - -C "$HOME"
chmod 700 ~/.caa-writer/android
chmod 600 ~/.caa-writer/android/*

python3 scripts/android_signing.py prepare    # deve accettare l'impronta attesa
python3 scripts/android_signing.py build      # firma e verifica un APK di prova
```

Se `prepare` rifiuta la chiave, l'impronta non corrisponde a quella attesa:
fermarsi e controllare il backup invece di forzare la build. Se il ripristino
avviene su un'altra macchina, i secret di GitHub restano validi e non vanno
toccati.

## Sostituzione della chiave (solo se inevitabile)

Sostituire la chiave interrompe gli aggiornamenti: Android risponde
`INSTALL_FAILED_UPDATE_INCOMPATIBLE` perché la firma del nuovo APK non coincide
con quella installata. Le alternative sono disinstallare e reinstallare (con
perdita dei dati locali) oppure cambiare `applicationId`, cioè pubblicare
un'altra app.

Se la sostituzione è deliberata:

1. `python3 scripts/android_signing.py init --keystore <nuovo percorso>`
2. aggiornare `EXPECTED_CERT_SHA256` in `scripts/android_signing.py` con la nuova
   impronta;
3. rigenerare i secret con `export-secret`;
4. aggiornare questo documento (impronta, data, motivo);
5. usare `prepare --allow-key-rotation` una volta, per confermare la scelta.

## Cosa non fare

- Non committare `*.keystore`, `*.jks`, `signing.properties`, `keystore.env`:
  `.gitignore` li esclude, ma un `git add -f` li aggirerebbe.
- Non incollare password in issue, commit, chat, screenshot o log CI. Lo script
  maschera le password nei comandi che stampa.
- Non rigenerare la chiave «per pulizia»: è permanente.
- Non allegare a una release APK `*unsigned*` o firmati con la debug keystore.

## Problemi noti

| Sintomo | Causa | Rimedio |
| --- | --- | --- |
| Gradle produce `app-universal-release-unsigned.apk` | `prepare` non eseguito o keystore assente | `python3 scripts/android_signing.py prepare` |
| `INSTALL_PARSE_FAILED_NO_CERTIFICATES` | APK non firmato | usare l'APK prodotto da `build`, non quello non firmato |
| `INSTALL_FAILED_UPDATE_INCOMPATIBLE` | chiave diversa da quella installata | ripristinare la chiave originale; non forzare |
| `Invalid classfile header` / `is not a directory` in Gradle | file AppleDouble `._*` del volume exFAT | `prepare` li rimuove dal progetto generato; usare `COPYFILE_DISABLE=1` |
| `apksigner verify` segnala solo v1 | firma applicata con strumenti esterni | rifare la build con `build` o usare `sign` |
