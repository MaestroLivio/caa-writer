//! OAuth desktop. Solo lo stato del collegamento attraversa il confine Tauri.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use keyring::Entry;
use reqwest::{blocking::Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const STORE_ERROR: &str = "Impossibile accedere alle credenziali protette del sistema.";
const CANCELLED: &str = "Accesso Google annullato.";
const NETWORK: &str = "Google non raggiungibile. Controlla la rete e riprova.";
static OPERATION: Mutex<()> = Mutex::new(());
static CANCEL: AtomicBool = AtomicBool::new(false);

#[derive(Deserialize)]
struct Desktop {
    client_id: String,
    client_secret: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Link {
    client_id: String,
    account: String,
    email: String,
    refresh: String,
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: Option<String>,
    scope: Option<String>,
}

fn config(path: &Path) -> Result<Option<Desktop>, String> {
    #[derive(Deserialize)]
    struct Config {
        installed: Desktop,
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("File di configurazione Google non leggibile.".into()),
    };
    let config: Config = serde_json::from_slice(&bytes)
        .map_err(|_| "Serve il file JSON di un client OAuth Google di tipo Desktop.")?;
    if !config
        .installed
        .client_id
        .ends_with(".apps.googleusercontent.com")
    {
        return Err("Identificativo del client Google non valido.".into());
    }
    Ok(Some(config.installed))
}

fn entry(dir: &Path, id: &str) -> Result<Entry, String> {
    let key = Sha256::digest(format!("{}\0{id}", dir.display()).as_bytes());
    Entry::new("CAA Writer Google Drive", &URL_SAFE_NO_PAD.encode(key))
        .map_err(|_| STORE_ERROR.into())
}

fn remove(entry: &Entry) -> Result<(), String> {
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(STORE_ERROR.into()),
    }
}

pub fn forget(dir: &Path, id: &str) -> Result<(), String> {
    let _guard = OPERATION
        .try_lock()
        .map_err(|_| "Termina prima l'operazione Google Drive.")?;
    crate::drive_sync::pause(dir, id)?;
    remove(&entry(dir, id)?)
}

fn nonce() -> Result<String, String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "Impossibile generare la sessione Google.")?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn authorize_url(
    client: &Desktop,
    redirect: &str,
    state: &str,
    verifier: &str,
) -> Result<Url, String> {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth")
        .map_err(|_| "Indirizzo Google non valido.")?;
    url.query_pairs_mut().extend_pairs([
        ("client_id", client.client_id.as_str()),
        ("redirect_uri", redirect),
        ("response_type", "code"),
        ("scope", SCOPE),
        ("state", state),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
        ("access_type", "offline"),
        ("prompt", "select_account consent"),
    ]);
    Ok(url)
}

fn callback(line: &str, state: &str) -> Option<Result<String, String>> {
    let target = line.strip_prefix("GET ")?.split_once(' ')?.0;
    if !target.starts_with("/?") {
        return None;
    }
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    let one = |key: &str| {
        let mut values = url.query_pairs().filter(|(k, _)| k == key);
        let value = values.next()?.1.into_owned();
        (values.next().is_none() && !value.is_empty()).then_some(value)
    };
    if one("state")? != state {
        return None;
    }
    if url.query_pairs().any(|(key, _)| key == "error") {
        return Some(Err(CANCELLED.into()));
    }
    Some(Ok(one("code")?))
}

fn check_cancel() -> Result<(), String> {
    if CANCEL.load(Ordering::Acquire) {
        Err(CANCELLED.into())
    } else {
        Ok(())
    }
}

fn wait(listener: TcpListener, state: &str) -> Result<String, String> {
    let start = Instant::now();
    listener
        .set_nonblocking(true)
        .map_err(|_| "Errore del servizio locale Google.")?;
    while start.elapsed() < Duration::from_secs(180) {
        check_cancel()?;
        let (mut stream, _) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(_) => return Err("Impossibile ricevere la risposta di Google.".into()),
        };
        let timeout = Some(Duration::from_secs(2));
        if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
            continue;
        }
        let mut line = String::new();
        let mut reader = BufReader::new((&stream).take(16384));
        if reader.read_line(&mut line).is_err() {
            continue;
        }
        let result = callback(&line, state);
        let Some(result) = result else {
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
            continue;
        };
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\nTorna a CAA Writer per controllare l'esito. Puoi chiudere questa scheda.");
        return result;
    }
    Err("Accesso scaduto dopo tre minuti. Riprova.".into())
}

fn exchange(
    http: &Client,
    client: &Desktop,
    mut form: Vec<(&str, String)>,
) -> Result<Tokens, String> {
    form.push(("client_id", client.client_id.clone()));
    if let Some(secret) = &client.client_secret {
        form.push(("client_secret", secret.clone()));
    }
    let response = http
        .post("https://oauth2.googleapis.com/token")
        .form(&form)
        .send()
        .map_err(|_| NETWORK)?;
    if !response.status().is_success() {
        return Err(
            "Accesso rifiutato o scaduto. Controlla il client OAuth e ripeti l'accesso.".into(),
        );
    }
    let tokens: Tokens = response.json().map_err(|_| "Risposta Google incompleta.")?;
    if tokens
        .scope
        .as_ref()
        .is_some_and(|s| !s.split_whitespace().any(|v| v == SCOPE))
    {
        return Err("Autorizzazione Google Drive non concessa.".into());
    }
    Ok(tokens)
}

fn login(http: &Client, client: &Desktop) -> Result<Tokens, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|_| "Porta locale non disponibile.")?;
    let redirect = format!(
        "http://{}/",
        listener.local_addr().map_err(|_| "Errore porta locale.")?
    );
    let (state, verifier) = (nonce()?, nonce()?);
    let url = authorize_url(client, &redirect, &state, &verifier)?;
    #[cfg(target_os = "macos")]
    let mut browser = crate::process::command("open");
    #[cfg(target_os = "windows")]
    let mut browser = {
        let mut cmd = crate::process::command("rundll32.exe");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    };
    let mut child = browser
        .arg(url.as_str())
        .spawn()
        .map_err(|_| "Impossibile aprire il browser.")?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    let code = wait(listener, &state)?;
    check_cancel()?;
    exchange(
        http,
        client,
        vec![
            ("grant_type", "authorization_code".into()),
            ("code", code),
            ("redirect_uri", redirect),
            ("code_verifier", verifier),
        ],
    )
}

pub fn run(
    dir: &Path,
    id: &str,
    action: &str,
    check: impl Fn() -> Result<(), String>,
) -> Result<Value, String> {
    authorized(dir, id, action, check, |_, _, _, status| Ok(status))
}

pub fn authorized(
    dir: &Path,
    id: &str,
    action: &str,
    check: impl Fn() -> Result<(), String>,
    operation: impl FnOnce(&Client, &str, &str, Value) -> Result<Value, String>,
) -> Result<Value, String> {
    if action == "cancel" {
        CANCEL.store(true, Ordering::Release);
        return Ok(Value::Null);
    }
    let _guard = OPERATION
        .try_lock()
        .map_err(|_| "Operazione Google Drive già in corso.")?;
    CANCEL.store(false, Ordering::Release);
    check()?;
    let store = entry(dir, id)?;
    let path = dir.join("google-oauth.json");
    if action == "pause" {
        crate::drive_sync::pause(dir, id)?;
        return Ok(Value::Null);
    }
    if action == "disconnect" {
        crate::drive_sync::pause(dir, id)?;
        remove(&store)?;
        return Ok(json!({"supported":true,"configured":path.is_file(),"path":path}));
    }
    let previous: Option<Link> = match store.get_password() {
        Ok(text) => Some(serde_json::from_str(&text).map_err(|_| STORE_ERROR)?),
        Err(keyring::Error::NoEntry) => None,
        Err(_) => return Err(STORE_ERROR.into()),
    };
    if action == "status" {
        return Ok(
            json!({"supported":true,"configured":path.is_file(),"path":path,
            "email":previous.map(|p| p.email)}),
        );
    }
    let client = config(&path)?.ok_or("Configura prima il client desktop Google.")?;
    let http = Client::builder()
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| NETWORK)?;
    let tokens = match (action, previous.as_ref()) {
        ("connect", None) => login(&http, &client)?,
        ("verify", Some(link)) if link.client_id == client.client_id => exchange(
            &http,
            &client,
            vec![
                ("grant_type", "refresh_token".into()),
                ("refresh_token", link.refresh.clone()),
            ],
        )?,
        _ => return Err("Collegamento non valido. Scollega il profilo e ripeti l'accesso.".into()),
    };
    check_cancel()?;
    let about: Value = http
        .get("https://www.googleapis.com/drive/v3/about")
        .query(&[("fields", "user(permissionId,emailAddress)")])
        .bearer_auth(&tokens.access_token)
        .send()
        .map_err(|_| NETWORK)?
        .error_for_status()
        .map_err(|_| "Verifica le autorizzazioni e l'attivazione di Google Drive API.")?
        .json()
        .map_err(|_| "Risposta di Drive incompleta.")?;
    let field = |key: &str| {
        about["user"][key]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or("Identità Google Drive non disponibile.")
    };
    let account = field("permissionId")?;
    if previous.as_ref().is_some_and(|p| p.account != account) {
        return Err("Account diverso da quello collegato.".into());
    }
    let link = Link {
        account,
        email: field("emailAddress")?,
        client_id: client.client_id,
        refresh: tokens
            .refresh_token
            .or_else(|| previous.map(|p| p.refresh))
            .filter(|s| !s.is_empty())
            .ok_or("Accesso offline non autorizzato.")?,
    };
    check()?;
    check_cancel()?;
    store
        .set_password(&serde_json::to_string(&link).map_err(|_| STORE_ERROR)?)
        .map_err(|_| STORE_ERROR)?;
    operation(
        &http,
        &tokens.access_token,
        &link.account,
        json!({"supported":true,"configured":true,"email":link.email}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Accesso Google interattivo con client desktop e portachiavi reale"]
    fn live_login_refresh_disconnect() -> Result<(), String> {
        let dir = std::env::var_os("CAA_DRIVE_TEST_DIR")
            .map(std::path::PathBuf::from)
            .ok_or("Imposta CAA_DRIVE_TEST_DIR sulla directory del client desktop.")?;
        let id = format!("oauth-test-{}", nonce()?);
        let call = |action| run(&dir, &id, action, || Ok(()));
        let status = call("status")?;
        if status["configured"] != true || !status["email"].is_null() {
            return Err("Configurazione mancante o profilo di prova già presente.".into());
        }
        let result = (|| {
            let linked = call("connect")?;
            if linked["email"].as_str().is_none() || call("status")?["email"] != linked["email"] {
                return Err("Identità non conservata nel portachiavi.".to_string());
            }
            if call("verify")?["email"] != linked["email"] {
                return Err("Identità cambiata durante il rinnovo.".into());
            }
            Ok(())
        })();
        call("disconnect")?;
        if !call("status")?["email"].is_null() {
            return Err("Scollegamento non riuscito.".into());
        }
        result
    }

    #[test]
    fn loopback_ignores_unrelated_requests_and_never_echoes_code() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || wait(listener, "test-state"));
        let browser = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let bad = browser
            .get(format!("http://{addr}/?code=other&state=wrong"))
            .send()
            .unwrap();
        assert_eq!(bad.status().as_u16(), 400);
        let ok = browser
            .get(format!(
                "http://{addr}/?code=local-test-code&state=test-state"
            ))
            .send()
            .unwrap();
        assert!(ok.status().is_success());
        assert!(!ok.text().unwrap().contains("local-test-code"));
        assert_eq!(worker.join().unwrap().unwrap(), "local-test-code");
    }

    #[test]
    fn config_accepts_only_desktop_and_never_uses_custom_endpoints() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("google-oauth.json");
        assert!(config(&file).unwrap().is_none());
        std::fs::write(
            &file,
            r#"{"web":{"client_id":"test.apps.googleusercontent.com"}}"#,
        )
        .unwrap();
        assert!(config(&file).is_err());
        std::fs::write(&file, r#"{"installed":{"client_id":"test.apps.googleusercontent.com","auth_uri":"https://example.invalid"}}"#).unwrap();
        let client = config(&file).unwrap().unwrap();
        let url = authorize_url(&client, "http://127.0.0.1:1234/", "state", "test").unwrap();
        assert_eq!(url.host_str(), Some("accounts.google.com"));
    }

    #[test]
    fn callback_requires_exact_state_and_unique_code() {
        assert_eq!(
            callback("GET /?code=a%2Bb&state=ok HTTP/1.1", "ok"),
            Some(Ok("a+b".into()))
        );
        for query in [
            "code=a",
            "state=no&code=a",
            "state=ok&state=no&code=a",
            "state=ok&code=a&code=b",
        ] {
            assert!(callback(&format!("GET /?{query} HTTP/1.1"), "ok").is_none());
        }
        assert_eq!(
            callback("GET /?error=access_denied&state=ok HTTP/1.1", "ok"),
            Some(Err(CANCELLED.into()))
        );
    }

    #[test]
    fn authorization_uses_pkce_and_only_drive_file() {
        let client = Desktop {
            client_id: "example".into(),
            client_secret: Some("private".into()),
        };
        let verifier = nonce().unwrap();
        let url = authorize_url(&client, "http://127.0.0.1:1234/", "abcd", &verifier).unwrap();
        assert!(!url.as_str().contains(&verifier));
        assert!(!url.as_str().contains("private"));
        let params: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(params["scope"], SCOPE);
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(
            params["code_challenge"],
            URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
        );
    }
}
