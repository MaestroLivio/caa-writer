//! Sincronizzazione desktop: ogni versione è un nuovo file. Nessuna cancellazione remota.
use crate::{
    drive_auth,
    engine::Engine,
    export,
    profiles::{self, Profile},
};
use reqwest::blocking::{Client, RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const FILES: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD: &str =
    "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&fields=id";
const LIMIT: u64 = 5 * 1024 * 1024;
const SETTINGS: &str = "profilo.json";

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn base(dir: &Path, id: &str) -> PathBuf {
    dir.join("drive").join(digest(id.as_bytes()))
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

#[derive(Deserialize, Serialize)]
struct Binding {
    owner: String,
    space: String,
}

impl Binding {
    fn read(root: &Path) -> Result<Option<Self>, String> {
        let data = match fs::read(root.join("active.json")) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("Impossibile leggere il collegamento Drive.".into()),
        };
        let binding: Self =
            serde_json::from_slice(&data).map_err(|_| "Configurazione Drive non valida.")?;
        if !valid_id(&binding.space) || !valid_id(&binding.owner) {
            return Err("Identificativo Drive non valido.".into());
        }
        Ok(Some(binding))
    }

    fn folder(&self, root: &Path) -> PathBuf {
        root.join(&self.owner).join(&self.space).join("CAA Writer")
    }
}

pub fn pause(dir: &Path, id: &str) -> Result<(), String> {
    match fs::remove_file(base(dir, id).join("active.json")) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("Impossibile sospendere Drive.".into()),
    }
}

#[derive(Serialize, Deserialize)]
struct Preferences {
    version: u8,
    name: String,
    age_theme: String,
    editor_level: u32,
    accessibility: Value,
    navigation: Value,
}

impl Preferences {
    fn from_profile(p: &Profile) -> Self {
        Self {
            version: 1,
            name: p.name.clone(),
            age_theme: p.age_theme.clone(),
            editor_level: p.editor_level,
            accessibility: p.accessibility.clone(),
            navigation: p.navigation.clone(),
        }
    }
    fn apply(self, p: &mut Profile) -> Result<(), String> {
        if self.version != 1
            || self.name.trim().is_empty()
            || !(1..=3).contains(&self.editor_level)
            || !self.accessibility.is_object()
            || !self.navigation.is_object()
        {
            return Err("Preferenze Drive non compatibili.".into());
        }
        p.name = self.name;
        p.age_theme = self.age_theme;
        p.editor_level = self.editor_level;
        p.accessibility = self.accessibility;
        p.navigation = self.navigation;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Remote {
    id: String,
    name: String,
    created_time: String,
    app_properties: Value,
}

struct Drive<'a> {
    http: &'a Client,
    token: &'a str,
}

impl Drive<'_> {
    fn check_folder(&self, id: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err("ID cartella non valido.".into());
        }
        let meta: Value = self
            .send(
                self.http
                    .get(format!("{FILES}/{id}"))
                    .query(&[("fields", "ownedByMe,shared,trashed,mimeType,appProperties")]),
            )?
            .json()
            .map_err(|_| "Verifica cartella Drive non riuscita.")?;
        if meta["ownedByMe"] != true
            || meta["shared"] != false
            || meta["trashed"] != false
            || meta["appProperties"]["caaWriter"] != "v1"
            || meta["mimeType"] != "application/vnd.google-apps.folder"
        {
            return Err(
                "Serve una cartella privata di CAA Writer di tua proprietà, fuori dal cestino."
                    .into(),
            );
        }
        Ok(())
    }
    fn send(&self, request: RequestBuilder) -> Result<Response, String> {
        let response = request
            .bearer_auth(self.token)
            .send()
            .map_err(|_| "Drive non raggiungibile. Le copie locali restano disponibili.")?;
        match response.status().as_u16() {
            200..=299 => Ok(response),
            401 => Err("Accesso scaduto. Verifica il collegamento Google.".into()),
            403 | 429 => {
                Err("Drive ha rifiutato il trasferimento. Verifica permessi e quota.".into())
            }
            code => Err(format!("Trasferimento Drive non completato (HTTP {code}).")),
        }
    }
    fn list(&self, space: Option<&str>) -> Result<Vec<Remote>, String> {
        let mut query="trashed=false and 'me' in owners and appProperties has { key='caaWriter' and value='v1' }".to_string();
        if let Some(id) = space {
            if !valid_id(id) {
                return Err("Cartella non valida.".into());
            }
            query.push_str(&format!(
                " and '{id}' in parents and mimeType!='application/vnd.google-apps.folder'"
            ));
        } else {
            query.push_str(" and mimeType='application/vnd.google-apps.folder'");
        }
        let mut all = Vec::new();
        let mut next = String::new();
        loop {
            let mut request = self.http.get(FILES).query(&[
                ("q", query.as_str()),
                (
                    "fields",
                    "nextPageToken,files(id,name,createdTime,appProperties)",
                ),
                ("orderBy", "createdTime desc"),
                ("pageSize", "100"),
            ]);
            if !next.is_empty() {
                request = request.query(&[("pageToken", &next)]);
            }
            let mut data: Value = self
                .send(request)?
                .json()
                .map_err(|_| "Elenco Drive illeggibile.")?;
            let page: Vec<Remote> = serde_json::from_value(data["files"].take())
                .map_err(|_| "Elenco Drive non valido.")?;
            all.extend(page);
            let Some(token) = data["nextPageToken"].as_str() else {
                break;
            };
            next = token.to_string();
        }
        Ok(all)
    }
    fn create(&self, name: &str) -> Result<String, String> {
        let data:Value=self.send(self.http.post(FILES).json(&json!({
            "name":format!("CAA Writer · {name}"),"mimeType":"application/vnd.google-apps.folder",
            "appProperties":{"caaWriter":"v1"}
        })))?.json().map_err(|_| "Creazione cartella non confermata.")?;
        data["id"]
            .as_str()
            .filter(|v| valid_id(v))
            .map(str::to_owned)
            .ok_or("ID cartella mancante.".into())
    }
    fn upload(
        &self,
        space: &str,
        name: &str,
        bytes: &[u8],
        files: &[Remote],
    ) -> Result<bool, String> {
        if bytes.len() as u64 > LIMIT {
            return Err("File oltre il limite di 5 MiB. Copia conservata localmente.".into());
        }
        let hash = digest(bytes);
        if files
            .iter()
            .any(|f| f.name == name && f.app_properties["sha256"] == hash)
        {
            return Ok(false);
        }
        let metadata =
            json!({"name":name,"parents":[space],"appProperties":{"caaWriter":"v1","sha256":hash}});
        let boundary = format!("caa_{}", &hash[..32]);
        let mut body=format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n--{boundary}\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let result: Value = self
            .send(
                self.http
                    .post(UPLOAD)
                    .header(
                        "Content-Type",
                        format!("multipart/related; boundary={boundary}"),
                    )
                    .body(body),
            )?
            .json()
            .map_err(|_| "Caricamento non confermato.")?;
        if result["id"].as_str().is_none() {
            return Err("Drive non ha confermato il file.".into());
        }
        Ok(true)
    }
    fn download(&self, file: &Remote) -> Result<Vec<u8>, String> {
        if !valid_id(&file.id) {
            return Err("ID file non valido.".into());
        }
        let mut bytes = Vec::new();
        self.send(self.http.get(format!("{FILES}/{}?alt=media", file.id)))?
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Trasferimento interrotto.")?;
        if bytes.len() as u64 > LIMIT || file.app_properties["sha256"] != digest(&bytes) {
            return Err("File incompleto o modificato fuori da CAA Writer.".into());
        }
        Ok(bytes)
    }
}

fn safe_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".caadoc")
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

fn restore(folder: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    if !safe_name(name) {
        return Err("Nome del documento non valido.".into());
    }
    let path = folder.join(name);
    let path = if path.exists() {
        if !path.is_symlink()
            && fs::metadata(&path).is_ok_and(|m| m.len() == bytes.len() as u64)
            && fs::read(&path).is_ok_and(|b| b == bytes)
        {
            return Ok(path);
        }
        folder.join(format!(
            "{}-{}.caadoc",
            &name[..name.len() - 7],
            &digest(bytes)[..12]
        ))
    } else {
        path
    };
    let mut tmp = path.clone();
    tmp.set_extension("download");
    let mut file = fs::File::options()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|_| "Impossibile creare la copia temporanea.")?;
    let result = (|| {
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| "Scrittura locale interrotta.")?;
        drop(file);
        let archive = zip::ZipArchive::new(fs::File::open(&tmp).map_err(|_| "File illeggibile.")?)
            .map_err(|_| "Archivio non valido.")?;
        if archive.decompressed_size().unwrap_or(u128::MAX) > 64 * 1024 * 1024 {
            return Err("Archivio troppo grande.");
        }
        let loaded = export::caadoc::load(&tmp).map_err(|_| "Documento Drive non valido.")?;
        if loaded.format_version > export::caadoc::FORMAT_VERSION {
            return Err("Documento di una versione futura.");
        }
        fs::hard_link(&tmp, &path)
            .map_err(|_| "Copia già presente o destinazione non disponibile.")?;
        Ok(path)
    })();
    let _ = fs::remove_file(tmp);
    result.map_err(str::to_owned)
}

pub fn run(
    engine: &Engine,
    id: &str,
    pin: &str,
    action: &str,
    selection: &str,
) -> Result<Value, String> {
    let dir = &engine.paths.data_dir;
    let root = base(dir, id);
    let background = action == "auto" || action == "folder";
    let check = || {
        let db = engine.db()?;
        if background {
            if profiles::active_profile(&db).as_deref() != Some(id) {
                return Err("Profilo non attivo.".into());
            }
        } else {
            profiles::require_creator(&db, pin)?;
        }
        profiles::get_profile(&db, id)?.ok_or("Profilo assente.".into())
    };
    let current = Binding::read(&root)?;
    if background && current.is_none() {
        return Ok(json!({"enabled":false}));
    }
    let profile = check()?;
    if action == "folder" || action == "status" {
        return Ok(
            json!({"enabled":current.is_some(),"folder":current.as_ref().map(|b|b.folder(&root))}),
        );
    }
    drive_auth::authorized(
        dir,
        id,
        "verify",
        || check().map(|_| ()),
        |http, token, account, _| {
            let drive = Drive { http, token };
            let owner = digest(account.as_bytes());
            let current = Binding::read(&root)?;
            if action == "spaces" {
                return Ok(json!({"spaces":drive.list(None)?}));
            }
            let binding = if action == "enable" {
                if current.is_some() {
                    return Err("Sincronizzazione già attiva.".into());
                }
                let space = if selection.is_empty() {
                    drive.create(&profile.name)?
                } else if drive.list(None)?.iter().any(|s| s.id == selection) {
                    selection.to_string()
                } else {
                    return Err("Cartella Drive non disponibile.".into());
                };
                let binding = Binding {
                    owner: owner.clone(),
                    space,
                };
                drive.check_folder(&binding.space)?;
                for other in profiles::list_profiles(&*engine.db()?)? {
                    if other.id != id
                        && Binding::read(&base(dir, &other.id))?
                            .is_some_and(|b| b.space == binding.space && b.owner == binding.owner)
                    {
                        return Err(
                            "Questa cartella è già associata a un altro profilo sul computer."
                                .into(),
                        );
                    }
                }
                fs::create_dir_all(binding.folder(&root))
                    .map_err(|_| "Cartella locale non disponibile.")?;
                export::write_atomic(
                    &root.join("active.json"),
                    &serde_json::to_vec(&binding).map_err(|_| "Configurazione non valida.")?,
                )?;
                binding
            } else {
                current.ok_or("Sincronizzazione sospesa.")?
            };
            if binding.owner != owner {
                return Err("Account diverso. Scollega il profilo prima di continuare.".into());
            }
            let folder = binding.folder(&root);
            let space = &binding.space;
            if action != "enable" {
                drive.check_folder(space)?;
            }
            let files = drive.list(Some(space))?;
            if action == "restore" {
                let file = files
                    .iter()
                    .find(|f| f.id == selection)
                    .ok_or("Versione non trovata.")?;
                let data = drive.download(file)?;
                let mut local = check()?;
                if file.name == SETTINGS {
                    let incoming: Preferences =
                        serde_json::from_slice(&data).map_err(|_| "Preferenze illeggibili.")?;
                    let old = serde_json::to_vec(&Preferences::from_profile(&local))
                        .map_err(|_| "Preferenze non disponibili.")?;
                    incoming.apply(&mut local)?;
                    drive.upload(space, SETTINGS, &old, &files)?;
                    let db = engine.db()?;
                    profiles::require_creator(&db, pin)?;
                    profiles::save_profile(&db, &local)?;
                    return Ok(json!({"settings":true}));
                }
                return Ok(json!({"restored":restore(&folder,&file.name,&data)?}));
            }
            if action == "list" || (action == "enable" && !selection.is_empty()) {
                return Ok(json!({"enabled":true,"folder":folder,"files":files}));
            }
            if !matches!(action, "sync" | "auto" | "enable") {
                return Err("Operazione Drive sconosciuta.".into());
            }
            let settings = serde_json::to_vec(&Preferences::from_profile(&check()?))
                .map_err(|_| "Preferenze non disponibili.")?;
            let mut uploaded = usize::from(drive.upload(space, SETTINGS, &settings, &files)?);
            let mut skipped = 0;
            for item in fs::read_dir(&folder).map_err(|_| "Cartella locale non disponibile.")? {
                let item = item.map_err(|_| "File locale non disponibile.")?;
                let name = item.file_name().to_string_lossy().to_string();
                if !safe_name(&name) || !item.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                let mut bytes = Vec::new();
                fs::File::open(item.path())
                    .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
                    .map_err(|_| "File locale illeggibile.")?;
                if bytes.len() as u64 > LIMIT {
                    skipped += 1;
                    continue;
                }
                check()?;
                uploaded += usize::from(drive.upload(space, &name, &bytes, &files)?);
            }
            if skipped > 0 {
                return Err(format!(
                    "{skipped} file oltre 5 MiB rimangono solo sul computer."
                ));
            }
            Ok(json!({"enabled":true,"folder":folder,"uploaded":uploaded,
            "files":if action=="auto"{Vec::new()}else if uploaded>0{drive.list(Some(space))?}else{files}}))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(folder: &Path) -> Vec<u8> {
        let data=serde_json::from_value(json!({"title":"Prova","content":{"type":"doc"},
            "plain_text":"La penna è blu.","preferences":[{"unit_key":"p1:1","symbol_id":"test",
            "locked":true,"hidden":false}],"assets":[{"symbol_id":"test","svg":"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"}]})).unwrap();
        let path = folder.join("Prova.caadoc");
        export::caadoc::save(&path, &data, &[]).unwrap();
        fs::read(path).unwrap()
    }

    #[test]
    fn restore_never_overwrites_or_escapes() {
        let dir = tempfile::tempdir().unwrap();
        let data = sample(dir.path());
        let file = dir.path().join("Prova.caadoc");
        assert_eq!(restore(dir.path(), "Prova.caadoc", &data).unwrap(), file);
        fs::write(&file, b"local").unwrap();
        let copy = restore(dir.path(), "Prova.caadoc", &data).unwrap();
        assert_ne!(copy, file);
        assert_eq!(fs::read(file).unwrap(), b"local");
        assert_eq!(fs::read(copy).unwrap(), data);
        for bad in [
            "../bad.caadoc",
            "a\\b.caadoc",
            "file.txt",
            "/path.caadoc",
            "d:alt.caadoc",
        ] {
            assert!(restore(dir.path(), bad, &data).is_err());
        }
        assert!(restore(dir.path(), "bad.caadoc", b"not a zip").is_err());
        assert!(!dir.path().join("bad.caadoc").exists());
    }

    #[test]
    fn preferences_keep_local_permissions_and_identity() {
        let mut local: Profile =
            serde_json::from_value(json!({"id":"here","name":"Locale","features":["boards"],
            "accessibility":{},"navigation":{},"voice":{"path":"local"}}))
            .unwrap();
        let mut prefs = Preferences::from_profile(&local);
        prefs.name = "Remoto".into();
        let json = serde_json::to_value(&prefs).unwrap();
        assert!(
            json.get("id").is_none()
                && json.get("voice").is_none()
                && json.get("features").is_none()
        );
        prefs.apply(&mut local).unwrap();
        assert_eq!(local.name, "Remoto");
        assert_eq!(local.id, "here");
        assert_eq!(local.features, ["boards"]);
        assert_eq!(local.voice["path"], "local");
    }

    #[test]
    fn pause_keeps_local_copies_separate() {
        let tmp = tempfile::tempdir().unwrap();
        let root = base(tmp.path(), "user");
        let binding = Binding {
            owner: "owner".into(),
            space: "folder".into(),
        };
        fs::create_dir_all(binding.folder(&root)).unwrap();
        let data = sample(&binding.folder(&root));
        fs::write(
            root.join("active.json"),
            serde_json::to_vec(&binding).unwrap(),
        )
        .unwrap();
        assert!(Binding::read(&root).unwrap().is_some());
        pause(tmp.path(), "user").unwrap();
        assert!(Binding::read(&root).unwrap().is_none());
        assert_eq!(
            fs::read(binding.folder(&root).join("Prova.caadoc")).unwrap(),
            data
        );
        assert_ne!(
            binding.folder(&root),
            binding.folder(&base(tmp.path(), "other"))
        );
    }

    #[test]
    #[ignore = "Crea una cartella di prova su Drive e la sposta nel cestino. Richiede consenso."]
    fn live_roundtrip() -> Result<(), String> {
        let dir = std::env::var_os("CAA_DRIVE_TEST_DIR")
            .map(PathBuf::from)
            .ok_or("Configurazione mancante")?;
        let temp = tempfile::tempdir().map_err(|_| "Directory temporanea non disponibile")?;
        let bytes = sample(temp.path());
        let id = format!(
            "sync-test-{}",
            temp.path().file_name().unwrap().to_string_lossy()
        );
        let result = drive_auth::authorized(
            &dir,
            &id,
            "connect",
            || Ok(()),
            |http, token, _, _| {
                let drive = Drive { http, token };
                let space = drive.create("Collaudo")?;
                let test = (|| -> Result<(), String> {
                    drive.check_folder(&space)?;
                    let config=br#"{"version":1,"name":"Collaudo","age_theme":"primaria","editor_level":2,"navigation":{},"accessibility":{}}"#;
                    drive.upload(&space, SETTINGS, config, &[])?;
                    drive.upload(&space, "Prova.caadoc", &bytes, &[])?;
                    let files = drive.list(Some(&space))?;
                    let settings = files
                        .iter()
                        .find(|f| f.name == SETTINGS)
                        .ok_or("Preferenze assenti")?;
                    let document = files
                        .iter()
                        .find(|f| f.name == "Prova.caadoc")
                        .ok_or("Documento assente")?;
                    if files.len() != 2
                        || drive.download(settings)? != config
                        || drive.upload(&space, "Prova.caadoc", &bytes, &files)?
                    {
                        return Err("Preferenze o deduplicazione non valide".into());
                    }
                    let remote = drive.download(document)?;
                    let local = temp.path().join("Prova.caadoc");
                    fs::write(&local, b"modifica locale").map_err(|_| "Errore prova locale")?;
                    let copy = restore(temp.path(), "Prova.caadoc", &remote)?;
                    let doc = export::caadoc::load(&copy)?;
                    if remote != bytes
                        || !doc.preferences.first().is_some_and(|p| p.locked)
                        || fs::read(&local).map_err(|_| "Errore lettura prova")?
                            != b"modifica locale"
                    {
                        return Err("Recupero non riuscito".into());
                    }
                    Ok(())
                })();
                let trashed: Value = drive
                    .send(
                        http.patch(format!("{FILES}/{space}?fields=trashed"))
                            .json(&json!({"trashed":true})),
                    )?
                    .json()
                    .map_err(|_| "Verificare il cestino")?;
                if trashed["trashed"] != true {
                    return Err("Cartella non cestinata".into());
                }
                eprintln!("Cartella di prova nel cestino.");
                test?;
                Ok(Value::Null)
            },
        );
        drive_auth::forget(&dir, &id)?;
        result.map(|_| ())
    }
}
