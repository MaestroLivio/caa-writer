# Collegare Google Drive a un profilo

Questa funzione riguarda la versione desktop in sviluppo per macOS e Windows. Il solo accesso non trasferisce documenti. La sincronizzazione richiede un consenso separato per ogni profilo. Android e PWA non gestiscono questo accesso.

## Preparazione del client Google

Questa operazione spetta a chi amministra il progetto Google di CAA Writer. Per il collaudo usa un account dedicato e dati fittizi.

1. Nella [console Google Cloud](https://console.cloud.google.com/) seleziona il progetto e abilita **Google Drive API**.
2. In Google Auth Platform configura il nome dell'app, i contatti e il pubblico consentito. Se l'app è in modalità di prova, aggiungi l'account di collaudo agli utenti di test.
3. Configura l'accesso ai dati con il solo ambito `https://www.googleapis.com/auth/drive.file`. Crea un client OAuth di tipo **App desktop** e scarica il JSON originale, che deve contenere la sezione `installed`.
4. Sul computer di prova apri **Gestione utenti → profilo salvato → Google Drive → Gestisci collegamento**. Se manca la configurazione, l'app mostra il percorso preciso. Copia lì il JSON con il nome `google-oauth.json`. Usa lo stesso client sulle postazioni autorizzate. Ogni postazione richiede il proprio accesso.
5. Seleziona **Ricontrolla configurazione**. Non inserire il JSON nel repository, nei documenti, nei log o in chat. Conserva il file nella cartella dati dell'utente, con accesso limitato al suo account di sistema.

Il percorso abituale su macOS è `~/Library/Application Support/org.caawriter.desktop/google-oauth.json`. Usa il percorso mostrato dall'app se differisce. La configurazione è comune ai profili della stessa installazione; l'autorizzazione è separata per profilo.

## Accesso e scollegamento

1. Salva il profilo e apri **Gestisci collegamento**. Se è impostato un PIN Creator, entra prima nella modalità autorizzata.
2. Premi **Accedi con Google**. Nel browser di sistema verifica l'app e l'account, poi conferma le autorizzazioni. Non inserire la password in CAA Writer.
3. Torna all'app entro tre minuti e controlla l'indirizzo dell'account mostrato. La scheda del browser conferma soltanto la ricezione della risposta. Puoi interrompere il tentativo con **Annulla accesso**.
4. Dopo un riavvio seleziona **Verifica accesso** per rinnovare la sessione e interrogare Drive. L'indirizzo mostrato all'apertura è quello memorizzato localmente: da solo non conferma che Google accetti ancora l'autorizzazione.
5. **Scollega account → Conferma scollegamento** elimina la credenziale locale del profilo su questa postazione. Non rimuove i file e non revoca l'accesso su altri dispositivi. Per revocare l'autorizzazione dell'app presso Google, usa le [connessioni del tuo account Google](https://myaccount.google.com/connections). Questo può interessare anche altri profili collegati allo stesso account.

Se l'autorizzazione è scaduta, è stata revocata o il client è cambiato, scollega il profilo e ripeti l'accesso. Se Drive non risponde, verifica rete, abilitazione dell'API e permessi dell'account. Se il deposito credenziali è indisponibile, sbloccalo e riprova. Non esiste un ripiego che salvi i token in chiaro.

## Attivazione e uso su due computer

1. **Sul primo computer**, in Gestione utenti, seleziona il profilo salvato e apri Google Drive → Gestisci collegamento → Configura sincronizzazione. Scegli «Crea una nuova cartella per il profilo». Controlla l'account e i dati indicati, spunta il consenso e premi **Attiva sincronizzazione**.
2. Usa quel profilo come profilo attivo. **Salva** propone una cartella locale dedicata per i nuovi documenti. Per includere un documento precedente usa **Salva con nome** e scegli la cartella indicata nel pannello Drive. I documenti salvati altrove e le sottocartelle restano esclusi. Tutti i `.caadoc` collocati direttamente nella cartella dedicata, comprese le immagini incorporate, saranno inviati automaticamente. Verifica prima di poter condividere i dati, soprattutto se riguardano minori.
3. **Sul secondo computer**, configura lo stesso client desktop, salva un profilo locale e collegalo allo stesso account Google. In Configura sincronizzazione scegli la cartella del primo computer, verificando nome, data e identificativo. Conferma l'attivazione e scegli **Recupera** per `Preferenze del profilo` e per ciascun documento desiderato. Apri i documenti dalla cartella indicata.
4. **Per ricevere modifiche successive**, usa **Versioni su Drive**, controlla la data e conferma il recupero. L'invio è automatico; la ricezione è manuale. Un documento locale diverso viene conservato e la copia ricevuta ha un suffisso. Prima del ripristino delle preferenze, l'app conserva su Drive anche le preferenze locali salvate. Salva eventuali modifiche aperte nel pannello prima del recupero.
5. **Sospendi** disattiva gli invii e conserva le copie. Per riprendere scegli di nuovo la stessa cartella. **Scollega account** sospende anche la sincronizzazione. Nessuna cancellazione locale viene propagata a Drive.

### Cosa viene trasferito

- Nome del profilo, tema, livello editor, accessibilità e navigazione, in `profilo.json`. Il PIN Creator, le autorizzazioni locali, la configurazione vocale del dispositivo, il database e i token restano sul computer.
- Documenti `.caadoc` fino a **5 MiB ciascuno**. Il recupero rifiuta archivi con dimensione decompressa dichiarata superiore a 64 MiB. Le versioni diverse occupano spazio separato. Non è prevista pulizia automatica.
- L'app prova l'invio con il profilo attivo all'avvio, dopo il salvataggio, al ritorno della rete e ogni tre minuti mentre è aperta. **Sincronizza ora** esegue un invio manuale. Senza rete, i file restano sul computer: mantienili nella cartella fino all'invio. Al ritorno della rete viene inviata la versione locale presente in quel momento.
- La cartella remota deve rimanere privata e di proprietà dell'account. Se un file è cambiato fuori da CAA Writer e la sua impronta non corrisponde, il recupero viene rifiutato.

## Contratto tecnico e collaudo

Il 27 dicembre 2026 la prova interattiva `drive_sync::tests::live_roundtrip` ha caricato su Drive un documento sintetico e preferenze fittizie, verificato la deduplicazione, riscaricato i dati, controllato il blocco del pittogramma e preservato una modifica locale concorrente. La cartella creata dal test è stata spostata nel cestino, con conferma di Drive. La prova richiede autorizzazione esplicita e non copre il flusso grafico su due computer fisici.

`src-tauri/src/drive_auth.rs` usa il browser esterno, PKCE S256, uno stato casuale e una porta temporanea su `127.0.0.1`. Gli indirizzi di autorizzazione, scambio e verifica sono fissi. Il client richiede accesso offline per rinnovare la sessione; la verifica legge `user(permissionId,emailAddress)` tramite `about.get`. Il token di accesso rimane nel processo Rust durante l'operazione. Il token di rinnovo, l'identificativo del client e l'identità dell'account sono conservati nel Portachiavi macOS o nella Gestione credenziali Windows, separati per directory dati e ID profilo. L'interfaccia riceve solo stato, percorso della configurazione e indirizzo email.

Da `src-tauri/`, `cargo test --locked --lib drive_auth` verifica la preparazione della richiesta, la configurazione, i parametri del ritorno e lo scambio HTTP locale con dati sintetici.

Per ripetere il collaudo con Google su macOS, esegui da `src-tauri/`:

```sh
CAA_DRIVE_TEST_DIR="$HOME/Library/Application Support/org.caawriter.desktop" \
  cargo test --locked --lib drive_auth::tests::live_login_refresh_disconnect -- --ignored --exact
```

Il test usa un identificativo temporaneo, apre il browser, verifica l'identità tramite Drive, rilegge la credenziale dal deposito del sistema, rinnova l'accesso e controlla lo scollegamento locale. L'autorizzazione presso Google resta valida. Non viene collegato alcun profilo dell'utente. Il 27 dicembre 2026 la prova è riuscita su macOS.

Per il collaudo dell'interfaccia, su entrambe le piattaforme:

- annullare nel browser e nell'app; verificare che il profilo resti scollegato;
- collegare due profili omonimi a due account di prova e controllare gli indirizzi dopo il riavvio;
- verificare il rinnovo, poi revocare l'accesso presso Google e controllare la gestione dell'errore;
- scollegare un solo profilo, verificare l'altro e provare l'eliminazione di un profilo fittizio collegato;
- riaprire un documento offline e confermare che non venga richiesto il login.

Riferimenti: [OAuth per app installate](https://developers.google.com/identity/protocols/oauth2/native-app), [autorizzazioni Drive](https://developers.google.com/workspace/drive/api/guides/api-specific-auth), [informazioni account Drive](https://developers.google.com/workspace/drive/api/guides/user-info).
