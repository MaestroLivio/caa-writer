# CAA Writer 0.19.0

**Android**: l'editor si può aprire offline. Il primo avvio evita di scaricare Horizon (circa 1,5 GB) e Piper desktop. L'APK usa le regole locali per la scelta dei simboli: non include il runtime ONNX necessario a Horizon.

**Horizon nelle versioni con ONNX**: il centro download mostra i byte trasferiti. Dopo un'interruzione, ripeti l'installazione: l'app riusa i file verificati e chiede al server i byte mancanti. Se il server invia il file intero, la copia parziale viene sostituita. Ogni file viene verificato con SHA-256.

**Google Drive su macOS e Windows**: collegamento facoltativo per profilo con client OAuth desktop da configurare. Dopo il consenso, invio automatico delle preferenze e dei documenti `.caadoc` fino a 5 MiB nella cartella dedicata. Recupero manuale delle versioni. [Guida alla configurazione](https://github.com/MaestroLivio/caa-writer/blob/v0.19.0/docs/GOOGLE_DRIVE.md).

**Salvataggi e aggiornamenti**: controlli aggiuntivi sugli archivi e sulle scritture concorrenti. Per aggiornare, usa gli allegati della release: l'apertura automatica degli installer è sospesa.
