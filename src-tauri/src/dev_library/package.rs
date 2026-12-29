//! Bozze v3 private. Il catalogo v2 resta la fonte dei documenti e dei ritiri.
use super::*;
mod rights;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap as Map, BTreeSet as Set};

pub(super) const FILE: &str = "library/.editor-packages.json";
type Result<T> = std::result::Result<T, String>;

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Catalog {
    schema: u8,
    packages: Map<String, Package>,
    aliases: Map<String, String>,
    #[serde(default, skip_serializing_if="Map::is_empty")]
    asset_reviews: Map<String, rights::Record>,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Package {
    name: String,
    description: String,
    version: String,
    order: Vec<String>,
    #[serde(default)]
    paths: Map<String, Route>,
    variants: Map<String, Variant>,
    cover: Option<Cover>,
    attribution: Option<Credit>,
    dependencies: Map<String, String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Route {
    label: String,
    documents: Vec<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cover {
    document_id: String,
    page_id: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Credit {
    author: String,
    source: String,
    license: String,
    constraints: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    family_id: String,
    support: String,
    #[serde(default)]
    local_exception: String,
    #[serde(default)]
    related: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    op: String,
    package_id: String,
    command: Command,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Command {
    Inspect {
        #[serde(default)]
        document_id: Option<String>,
    },
    Audit,
    AuditRights { #[serde(default)] all_packages: bool },
    ReviewAsset { record: rights::Record },
    SetPackageInfo {
        name: String,
        description: String,
    },
    ReorderPath {
        order: Vec<String>,
    },
    SetPath {
        path_id: String,
        path: Option<Route>,
    },
    SetMembership {
        document_id: String,
        destination: String,
    },
    LinkVariant {
        document_id: String,
        variant: Option<Variant>,
    },
    SetCoverPage {
        cover: Option<Cover>,
    },
    SetAttribution {
        attribution: Credit,
    },
    SetAlias {
        alias: String,
        document_id: Option<String>,
    },
    SetDependency {
        dependency: String,
        min_version: Option<String>,
    },
}

fn text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 1024 && !s.contains(['<', '>'])
}
fn label(s: &str) -> bool {
    text(s) && s.len() <= 128 && s.chars().all(|c| c.is_alphanumeric() || "-_.".contains(c))
}
fn hash(b: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(b))
}

fn read(resources: &Path, m: &LibraryManifest) -> Result<Catalog> {
    if m.version != 2 {
        return Err("Serve un catalogo v2".into());
    }
    let path = resources.join(FILE);
    check_descendant(resources, &path)?;
    if path.is_symlink() {
        return Err("Bozza non locale".into());
    }
    let stored = path.try_exists().map_err(|e| e.to_string())?;
    let mut c: Catalog = if stored {
        serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
    } else {
        Catalog {
            schema: 3,
            ..Default::default()
        }
    };
    if c.schema != 3 {
        return Err("Schema bozza non supportato".into());
    }
    let mut ids = Set::new();
    for p in &m.packages {
        if !label(&p.id) || !ids.insert(&p.id) {
            return Err(format!("ID pacchetto non valido o duplicato: {}", p.id));
        }
        c.packages.entry(p.id.clone()).or_insert_with(|| Package {
            name: p.name.clone(),
            version: p.version.clone(),
            ..Default::default()
        });
    }
    if c.packages.len() != ids.len() {
        return Err("Pacchetto senza origine v2".into());
    }
    let mut docs = Set::new();
    let mut paths = Set::new();
    let mut owned = Set::new();
    for p in c.packages.values() {
        for id in &p.order {
            if !owned.insert(id.clone()) {
                return Err(format!("Proprietario duplicato: {id}"));
            }
        }
    }
    for e in m.entries.iter().chain(&m.retired) {
        if !text(&e.id) || !docs.insert(e.id.clone()) || !paths.insert(normalize_relative(&e.path)?)
        {
            return Err(format!("Documento duplicato o non valido: {}", e.id));
        }
        if owned.insert(e.id.clone()) {
            c.packages
                .get_mut(&e.category_id)
                .ok_or_else(|| format!("Pacchetto assente per {}", e.id))?
                .order
                .push(e.id.clone());
        }
    }
    if !stored {
        // Stesso ordine iniziale della vista DEV v2, anche a parità di titolo.
        let titles: Map<_, _> = m
            .entries
            .iter()
            .chain(&m.retired)
            .map(|e| (e.id.clone(), e.title.to_lowercase()))
            .collect();
        for p in c.packages.values_mut() {
            p.order.sort_by(|a, b| titles.get(a).cmp(&titles.get(b)));
        }
    }
    if docs != owned {
        return Err("Documento orfano nella bozza".into());
    }
    Ok(c)
}

fn entry<'a>(m: &'a LibraryManifest, id: &str) -> Result<&'a LibraryEntry> {
    m.entries
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("Documento assente o ritirato: {id}"))
}
fn load(resources: &Path, e: &LibraryEntry) -> Result<UniversalDocument> {
    let doc = crate::universal::load_from_caadoc(&resolve_existing(resources, &e.path)?)?;
    if doc.id != e.id {
        return Err(format!("ID interno diverso: {}", e.id));
    }
    Ok(doc)
}
fn cover_svg(resources: &Path, m: &LibraryManifest, p: &Package) -> Result<Option<String>> {
    let Some(c) = &p.cover else { return Ok(None) };
    let doc = load(resources, entry(m, &c.document_id)?)?;
    let i = doc
        .pages
        .iter()
        .position(|page| page.id == c.page_id)
        .ok_or("Pagina di copertina assente")?;
    let rendered = doc.render()?;
    Ok(Some(crate::universal::render_page_svg(
        rendered
            .pages
            .get(i)
            .ok_or("Copertina non renderizzabile")?,
    )))
}
fn validate(resources: &Path, m: &LibraryManifest, c: &Catalog) -> Result<()> {
    for (key, record) in &c.asset_reviews {
        record.validate()?;
        if key != &record.key() {return Err("Chiave di revisione non valida".into())}
    }
    for (alias, target) in &c.aliases {
        if !label(alias)
            || m.entries.iter().chain(&m.retired).any(|e| e.id == *alias)
            || c.aliases.contains_key(target)
        {
            return Err("Alias ciclico, concatenato o in conflitto".into());
        }
        entry(m, target)?;
    }
    for (id, p) in &c.packages {
        if !text(&p.name) {
            return Err("Nome del pacchetto mancante".into());
        }
        for (key, route) in &p.paths {
            if !label(key)
                || !text(&route.label)
                || route.documents.is_empty()
                || route.documents.iter().collect::<Set<_>>().len() != route.documents.len()
            {
                return Err(format!("Percorso non valido o duplicato: {key}"));
            }
            for doc in &route.documents {
                entry(m, doc)?;
            }
        }
        if let Some(credit) = &p.attribution {
            if ![
                &credit.author,
                &credit.source,
                &credit.license,
                &credit.constraints,
            ]
            .iter()
            .all(|v| text(v))
                || !reqwest::Url::parse(&credit.source).is_ok_and(|u| {
                    matches!(u.scheme(), "http" | "https")
                        && u.host().is_some()
                        && u.username().is_empty()
                        && u.password().is_none()
                })
            {
                return Err("Attribuzione incompleta o fonte non valida".into());
            }
        }
        if let Some(cover) = &p.cover {
            if !p.order.contains(&cover.document_id) {
                return Err("Copertina di un altro pacchetto".into());
            }
            cover_svg(resources, m, p)?;
        }
        for (doc, v) in &p.variants {
            if !p.order.contains(doc)
                || !label(&v.family_id)
                || !text(&v.support)
                || v.local_exception.len() > 1024
            {
                return Err(format!("Variante non valida: {doc}"));
            }
            let mut seen = Set::new();
            for link in &v.related {
                if doc == link || !seen.insert(link) {
                    return Err("Riferimento duplicato o circolare".into());
                }
                entry(m, link)?;
            }
        }
        let mut stack = vec![id];
        let mut visited = Set::new();
        while let Some(key) = stack.pop() {
            if !visited.insert(key) {
                continue;
            }
            let parent = c.packages.get(key).ok_or("Dipendenza assente")?;
            for (dep, min) in &parent.dependencies {
                if dep == id {
                    return Err("Ciclo nelle dipendenze".into());
                }
                let version = &c.packages.get(dep).ok_or("Dipendenza assente")?.version;
                let parse = |s: &str| {
                    s.split('.')
                        .map(|x| {
                            x.parse::<u32>()
                                .map_err(|_| "Versione non valida".to_string())
                        })
                        .collect::<Result<Vec<_>>>()
                };
                if parse(version)? < parse(min)? {
                    return Err(format!("Versione insufficiente: {dep}"));
                }
                stack.push(dep);
            }
        }
    }
    Ok(())
}

pub(super) fn check_stage(resources: &Path) -> Result<()> {
    if !resources
        .join(FILE)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Ok(());
    }
    let m = read_manifest(resources)?;
    validate(resources, &m, &read(resources, &m)?)
}

pub(super) fn incoming(resources: &Path, m: &LibraryManifest, target: &str) -> Result<Vec<String>> {
    if !resources.join(FILE).exists() {
        return Ok(vec![]);
    }
    let c = read(resources, m)?;
    let mut links = Vec::new();
    for (id, p) in c.packages {
        if p.cover.is_some_and(|cover| cover.document_id == target) {
            links.push(format!("Copertina {id}"))
        }
        for route in p.paths.values() {
            if route.documents.iter().any(|d| d == target) {
                links.push(format!("Percorso {id} · {}", route.label))
            }
        }
        for (source, v) in p.variants {
            if v.related.iter().any(|link| link == target) {
                links.push(format!("Variante {source}"))
            }
        }
    }
    for (alias, to) in c.aliases {
        if to == target {
            links.push(format!("Alias {alias}"))
        }
    }
    Ok(links)
}

pub(super) fn project(
    resources: &Path,
    m: &LibraryManifest,
    packages: &mut Vec<DevPackage>,
) -> Result<()> {
    if !resources
        .join(FILE)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Ok(());
    }
    let c = read(resources, m)?;
    let mut documents: Map<_, _> = packages
        .drain(..)
        .flat_map(|p| p.documents)
        .map(|d| (d.id.clone(), d))
        .collect();
    for (id, p) in c.packages {
        let docs: Vec<_> = p
            .order
            .iter()
            .filter_map(|key| documents.remove(key))
            .collect();
        packages.push(DevPackage {
            id,
            name: p.name,
            description: p.description,
            count: docs.len(),
            documents: docs,
        });
    }
    packages.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    if !documents.is_empty() {
        return Err("Proiezione incompleta".into());
    }
    Ok(())
}

fn audit(resources: &Path, m: &LibraryManifest, c: &Catalog) -> Result<Value> {
    let mut documents = Vec::new();
    let mut unresolved = Vec::new();
    for e in &m.entries {
        let doc = load(resources, e)?;
        for page in &doc.pages {
            for el in &page.elements {
                let cells = el
                    .grid
                    .iter()
                    .flat_map(|g| &g.cells)
                    .filter_map(|cell| cell.action.as_ref());
                for link in el
                    .action
                    .iter()
                    .chain(cells)
                    .filter_map(|a| a.target_document.as_ref())
                {
                    if !m.entries.iter().any(|d| d.id == *link || d.path == *link)
                        && !c.aliases.contains_key(link)
                    {
                        unresolved.push(json!({"from":e.id,"target":link}));
                    }
                }
            }
        }
        let owner = c
            .packages
            .iter()
            .find(|(_, p)| p.order.contains(&e.id))
            .ok_or("Documento orfano")?
            .0;
        let path = resolve_existing(resources, &e.path)?;
        documents.push(json!({"id":e.id,"package_id":owner,"file":e.path,
            "sha256":hash(std::fs::read(path).map_err(|e|e.to_string())?),
            "preview":e.preview,"preview_present":checked_preview(resources,e)?.is_file()}));
    }
    Ok(
        json!({"packages":c.packages.len(),"documents":documents.len(),"index":documents,
        "duplicates":0,"orphans":0,"unresolved":unresolved,"retired":m.retired.len()}),
    )
}

pub(super) fn review(resources: &Path, request: &Value, commit: bool) -> Result<Value> {
    let change = &request["change"];
    let Request {
        op,
        package_id: id,
        command,
    } = serde_json::from_value(change.clone())
        .map_err(|e| format!("Comando pacchetto non valido: {e}"))?;
    if op != "package" {
        return Err("Operazione non valida".into());
    }
    // La rimozione richiede null esplicito, mai una proprietà dimenticata.
    let optional = match &command {
        Command::SetPath { .. } => Some("path"),
        Command::LinkVariant { .. } => Some("variant"),
        Command::SetCoverPage { .. } => Some("cover"),
        Command::SetAlias { .. } => Some("document_id"),
        Command::SetDependency { .. } => Some("min_version"),
        _ => None,
    };
    if let Some(field) = optional {
        if change["command"].get(field).is_none() {
            return Err(format!("Specificare {field} oppure null per rimuovere"));
        }
    }
    let m = read_manifest(resources)?;
    let mut c = read(resources, &m)?;
    let before = serde_json::to_value(&c).map_err(|e| e.to_string())?;
    let p = c.packages.get_mut(&id).ok_or("Pacchetto inesistente")?;
    let owned = |doc: &String| -> Result<()> {
        entry(&m, doc)?;
        if !p.order.contains(doc) {
            return Err("Documento di un altro pacchetto".into());
        }
        Ok(())
    };
    let readonly = matches!(command, Command::Inspect { .. } | Command::Audit | Command::AuditRights { .. });
    if commit && readonly {
        return Err("Verifica di sola lettura".into());
    }
    let mut pages = Vec::new();
    let mut report = Value::Null;
    let mut rights_report = Value::Null;
    let mut previous_review = Value::Null;
    match command {
        Command::Inspect { document_id } => {
            if let Some(doc) = document_id {
                owned(&doc)?;
                for page in load(resources, entry(&m, &doc)?)?.pages {
                    pages.push(page.id)
                }
            }
        }
        Command::AuditRights {all_packages} => rights_report = rights::audit(resources,&m,&c,&id,all_packages)?,
        Command::ReviewAsset {record} => {
            if change["command"]["record"].get("evidence").is_none() {
                return Err("Indicare evidence oppure null per registrare un blocco".into());
            }
            owned(&record.document_id)?;
            record.check(resources,&m)?;
            previous_review = json!(c.asset_reviews.insert(record.key(),record));
        }
        Command::Audit => report = audit(resources, &m, &c)?,
        Command::SetPackageInfo { name, description } => {
            if !text(&name) || description.len() > 2048 {
                return Err("Nome o descrizione non validi".into());
            }
            p.name = name;
            p.description = description;
        }
        Command::ReorderPath { order } => {
            let active = p
                .order
                .iter()
                .filter(|x| entry(&m, x).is_ok())
                .collect::<Set<_>>();
            if order.len() != active.len() || active != order.iter().collect() {
                return Err("Ordine incompleto, duplicato o con documenti esterni".into());
            }
            let mut next = order.into_iter();
            for key in &mut p.order {
                if entry(&m, key).is_ok() {
                    *key = next.next().ok_or("Ordine incompleto")?
                }
            }
        }
        Command::SetPath { path_id, path } => {
            if let Some(route) = path {
                p.paths.insert(path_id, route);
            } else {
                p.paths.remove(&path_id);
            }
        }
        Command::SetMembership {
            document_id,
            destination,
        } => {
            owned(&document_id)?;
            if destination == id {
                return Err("Destinazione uguale all’origine".into());
            }
            if p.variants.contains_key(&document_id) {
                return Err("Scollega prima la variante dalla famiglia".into());
            }
            p.order.retain(|d| *d != document_id);
            c.packages
                .get_mut(&destination)
                .ok_or("Destinazione assente")?
                .order
                .push(document_id);
        }
        Command::LinkVariant {
            document_id,
            variant,
        } => {
            owned(&document_id)?;
            if let Some(v) = variant {
                p.variants.insert(document_id, v);
            } else {
                p.variants.remove(&document_id);
            }
        }
        Command::SetCoverPage { cover } => p.cover = cover,
        Command::SetAttribution { attribution } => p.attribution = Some(attribution),
        Command::SetAlias { alias, document_id } => {
            if let Some(old) = c.aliases.get(&alias) {
                owned(old)?
            }
            if let Some(doc) = document_id {
                owned(&doc)?;
                c.aliases.insert(alias, doc);
            } else {
                c.aliases.remove(&alias);
            }
        }
        Command::SetDependency {
            dependency,
            min_version,
        } => {
            if let Some(min) = min_version {
                p.dependencies.insert(dependency, min);
            } else {
                p.dependencies.remove(&dependency);
            }
        }
    }
    validate(resources, &m, &c)?;
    let after = serde_json::to_value(&c).map_err(|e| e.to_string())?;
    if !readonly && before == after {
        return Err("Nessuna variazione".into());
    }
    let package = c.packages.get(&id).ok_or("Pacchetto assente")?;
    let svg = cover_svg(resources, &m, package)?;
    let mut blockers = vec!["Verifica delle fonti degli asset ancora necessaria"];
    if package.attribution.is_none() {
        blockers.push("Attribuzione del pacchetto mancante")
    }
    let revision = hash(
        json!([
            generation::current(resources)?,
            hash(std::fs::read(manifest_path(resources)).map_err(|e| e.to_string())?),
            before,
            change,
            svg
        ])
        .to_string(),
    );
    if commit {
        if request["revision"] != revision {
            return Err(crate::dev_design::STALE.into());
        }
        std::fs::write(
            resources.join(FILE),
            serde_json::to_vec_pretty(&after).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    let order: Vec<_> = package
        .order
        .iter()
        .filter(|x| entry(&m, x).is_ok())
        .collect();
    let mut affected: Vec<_> = c
        .packages
        .keys()
        .filter(|k| before["packages"][*k] != after["packages"][*k])
        .collect();
    if before["aliases"] != after["aliases"] || before["asset_reviews"] != after["asset_reviews"] {
        affected.push(&id);
    }
    Ok(
        json!({"schema":3,"package_id":id,"package":package,"order":order,"pages":pages,
        "cover_svg":svg,"aliases":c.aliases,"audit":report,"rights":rights_report,"previous_review":previous_review,"distributable":false,"blockers":blockers,
        "before":before["packages"][&id],"affected":affected,"revision":revision,"saved":commit}),
    )
}

/// Se la redazione ha una bozza, solo la sessione DEV può cercarne i percorsi.
pub(crate) fn activity_index(
    resources: &Path,
) -> Result<Map<String, crate::template_catalog::Activity>> {
    let mut index = Map::new();
    if !enabled()
        || !resources
            .join(FILE)
            .try_exists()
            .map_err(|e| e.to_string())?
    {
        return Ok(index);
    }
    let m = read_manifest(resources)?;
    let c = read(resources, &m)?;
    for (owner, p) in &c.packages {
        for (id, v) in &p.variants {
            if let Ok(e) = entry(&m, id) {
                let mut a = crate::template_catalog::Activity::from_entry(e);
                a.family_id = Some(format!("{owner}:{}", v.family_id));
                a.label = v.family_id.clone();
                a.support = Some(v.support.clone());
                a.editorial = true;
                a.related = v.related.clone();
                index.insert(id.clone(), a);
            }
        }
    }
    for p in c.packages.values() {
        for route in p.paths.values() {
            for id in &route.documents {
                if let Ok(e) = entry(&m, id) {
                    let a = index
                        .entry(id.clone())
                        .or_insert_with(|| crate::template_catalog::Activity::from_entry(e));
                    a.paths.push(route.label.clone());
                    a.editorial = true;
                }
            }
        }
    }
    Ok(index)
}
