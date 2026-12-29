//! Riscontri locali. Una corrispondenza binaria non autorizza la distribuzione.
use super::*;
use std::io::Read;

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Evidence {
    author: String,
    holder: String,
    source: String,
    license: String,
    license_url: String,
    constraints: String,
    modifications: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub document_id: String,
    asset: String,
    sha256: String,
    note: String,
    evidence: Option<Evidence>,
}

impl Record {
    pub fn key(&self) -> String {
        hash(json!([self.document_id, self.asset, self.sha256]).to_string())
    }
    pub fn validate(&self) -> Result<()> {
        if !text(&self.note)
            || !text(&self.document_id)
            || !self.asset.starts_with("assets/")
            || !text(&self.asset)
            || self.sha256.len() != 64
            || !self.sha256.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Indicare documento, allegato, impronta e motivazione".into());
        }
        if let Some(e) = &self.evidence {
            let url = |s: &str| {
                reqwest::Url::parse(s).is_ok_and(|u| {
                    matches!(u.scheme(), "http" | "https")
                        && u.host().is_some()
                        && u.username().is_empty()
                        && u.password().is_none()
                })
            };
            if ![
                &e.author,
                &e.holder,
                &e.source,
                &e.license,
                &e.license_url,
                &e.constraints,
                &e.modifications,
            ]
            .iter()
            .all(|v| text(v))
                || !url(&e.source)
                || !url(&e.license_url)
            {
                return Err(
                    "Completare i dati della fonte, della licenza e delle modifiche".into(),
                );
            }
        }
        Ok(())
    }
    pub fn check(&self, resources: &Path, m: &LibraryManifest) -> Result<()> {
        self.validate()?;
        let e = entry(m, &self.document_id)?;
        if assets(resources, e)?.get(&self.asset) != Some(&self.sha256) {
            return Err("Allegato assente o diverso. Ripetere l’analisi dei diritti".into());
        }
        Ok(())
    }
}

fn assets(resources: &Path, e: &LibraryEntry) -> Result<Map<String, String>> {
    let path = resolve_existing(resources, &e.path)?;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut files = Map::new();
    let mut total = 0;
    for i in 0..zip.len() {
        let f = zip.by_index(i).map_err(|e| e.to_string())?;
        if f.is_dir() || !f.name().starts_with("assets/") {
            continue;
        }
        let name = f.name().to_owned();
        if f.enclosed_name().is_none() || files.contains_key(&name) || !text(&name) {
            return Err(format!("{} · nome allegato ambiguo", e.id));
        }
        let mut digest = Sha256::new();
        let limit = 64 * 1024 * 1024;
        let size = std::io::copy(&mut f.take(limit + 1), &mut digest).map_err(|e| e.to_string())?;
        total += size;
        if size > limit || total > 512 * 1024 * 1024 {
            return Err(format!("{} · allegati troppo grandi per la verifica", e.id));
        }
        files.insert(name, format!("{:x}", digest.finalize()));
    }
    Ok(files)
}

// Risolvi i soli percorsi numerici del repertorio installato, mai URL o percorsi arbitrari.
fn candidates(
    resources: &Path,
    wanted: &Set<String>,
) -> Result<(usize, usize, Map<String, Set<u64>>)> {
    let base = resources.join("symbol-packs/arasaac");
    let manifest = base.join("manifest.json");
    check_descendant(resources, &manifest)?;
    let mut index: Map<String, Set<u64>> = Map::new();
    if !manifest.try_exists().map_err(|e| e.to_string())? {
        return Ok((0, 0, index));
    }
    let data: Value = serde_json::from_slice(&std::fs::read(manifest).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    if data["pack"]["id"] != "arasaac" {
        return Err("Repertorio ARASAAC non riconosciuto".into());
    }
    let mut seen = Set::new();
    let mut missing = 0;
    let mut compared = 0;
    for s in data["symbols"].as_array().ok_or("Indice ARASAAC assente")? {
        let Some(id) = s["arasaac_id"].as_u64() else {
            missing += 1;
            continue;
        };
        let name = format!("svg/picto_{id}.svg");
        if s["file"] != name || s["source"] != format!("https://arasaac.org/pictograms/{id}") {
            missing += 1;
            continue;
        }
        if !seen.insert(id) {
            continue;
        }
        let path = base.join(name);
        if path.is_symlink() || base.join("svg").is_symlink() {
            return Err("Collegamento non ammesso nel repertorio".into());
        }
        if !path
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() > 0 && m.len() <= 16 * 1024 * 1024)
        {
            missing += 1;
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            missing += 1;
            continue;
        };
        compared += 1;
        let sha = hash(bytes);
        if wanted.contains(&sha) {
            index.entry(sha).or_default().insert(id);
        }
    }
    Ok((compared, missing, index))
}

// I simboli Core editoriali usano core.<nome>.svg. Gli spazi esterni
// vengono ignorati solo per il suggerimento, mai per l'impronta di revisione.
fn core_hint(
    resources: &Path,
    m: &LibraryManifest,
    doc: &str,
    asset: &str,
    sha: &str,
) -> Result<Option<&'static str>> {
    let Some(name) = asset.strip_prefix("assets/symbols/core.") else {
        return Ok(None);
    };
    if !label(name) || !name.ends_with(".svg") {
        return Ok(None);
    }
    let path = resources.join("symbol-packs/core/svg").join(name);
    check_descendant(resources, &path)?;
    if !path
        .metadata()
        .is_ok_and(|v| v.is_file() && v.len() <= 2_000_000)
    {
        return Ok(None);
    }
    let local = std::fs::read(path).map_err(|e| e.to_string())?;
    if hash(&local) == sha {
        return Ok(Some("identical"));
    }
    let path = resolve_existing(resources, &entry(m, doc)?.path)?;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut embedded = Vec::new();
    zip.by_name(asset)
        .map_err(|e| e.to_string())?
        .take(2_000_001)
        .read_to_end(&mut embedded)
        .map_err(|e| e.to_string())?;
    Ok((hash(&embedded) == sha
        && !local.trim_ascii().is_empty()
        && local.trim_ascii() == embedded.trim_ascii())
    .then_some("outer_whitespace"))
}

pub(super) fn audit(
    resources: &Path,
    m: &LibraryManifest,
    c: &Catalog,
    id: &str,
    all: bool,
) -> Result<Value> {
    let mut rows = Vec::new();
    let mut documents = Vec::new();
    let mut names: Map<String, Set<String>> = Map::new();
    let mut wanted = Set::new();
    let mut seen = Set::new();
    for (owner, p) in &c.packages {
        for doc in &p.order {
            let Some(e) = m.entries.iter().find(|e| e.id == *doc) else {
                continue;
            };
            let files = assets(resources, e)?;
            let include = all || owner == id;
            if include {
                documents.push(json!({"id":doc,"package_id":owner,"count":files.len()}));
            }
            for (asset, sha) in files {
                names
                    .entry(sha.clone())
                    .or_default()
                    .insert(asset.rsplit('/').next().unwrap_or("").to_string());
                if !include {
                    continue;
                }
                let key = hash(json!([doc, asset, sha]).to_string());
                seen.insert(key.clone());
                wanted.insert(sha.clone());
                rows.push((owner, doc, asset, sha, key));
            }
        }
    }
    let (catalog, missing, index) = candidates(resources, &wanted)?;
    let mut counts: Map<&str, usize> = Map::new();
    let mut items = Vec::new();
    for (owner, doc, asset, sha, key) in rows {
        let hits = index.get(&sha);
        let aliases = names.get(&sha).ok_or("Gruppo di allegati assente")?;
        let stem = asset.rsplit('/').next().unwrap_or("");
        let numeric = stem
            .strip_prefix("arasaac.picto.")
            .and_then(|v| v.strip_suffix(".svg"))
            .and_then(|v| v.parse::<u64>().ok());
        let kind = if aliases.len() > 1
            || hits.is_some_and(|h| h.len() > 1 || numeric.is_some_and(|n| !h.contains(&n)))
        {
            "ambiguous"
        } else if hits.is_some() {
            "exact"
        } else {
            "unmatched"
        };
        let record = c.asset_reviews.get(&key);
        let status = match record {
            None => "pending",
            Some(r) if r.evidence.is_some() => "documented",
            Some(_) => "blocked",
        };
        *counts.entry(kind).or_default() += 1;
        *counts.entry(status).or_default() += 1;
        items.push(json!({"package_id":owner,"document_id":doc,"asset":asset,"sha256":sha,
            "core_hint":core_hint(resources,m,doc,&asset,&sha)?,"names":aliases,"candidates":hits.cloned().unwrap_or_default(),"kind":kind,"status":status,"record":record}));
    }
    let stale = c
        .asset_reviews
        .iter()
        .filter(|(k, r)| {
            !seen.contains(*k) && (all || c.packages[id].order.contains(&r.document_id))
        })
        .count();
    Ok(
        json!({"documents":documents,"items":items,"unique":wanted.len(),"counts":counts,
        "catalog":catalog,"missing":missing,"stale":stale}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blocked() -> Record {
        Record {
            document_id: "doc".into(),
            asset: "assets/a.svg".into(),
            sha256: hash("img"),
            note: "Fonte incerta".into(),
            evidence: None,
        }
    }
    #[test]
    fn reviews_follow_occurrences_and_bytes() {
        let a = blocked();
        assert!(a.validate().is_ok());
        let mut b = a.clone();
        b.document_id = "copy".into();
        assert_ne!(a.key(), b.key());
        b = a.clone();
        b.asset = "assets/b.svg".into();
        assert_ne!(a.key(), b.key());
        b = a.clone();
        b.sha256 = hash("changed");
        assert_ne!(a.key(), b.key());
        b.note = " ".into();
        assert!(b.validate().is_err());
    }
    #[test]
    fn sources_must_be_complete() {
        let mut r = blocked();
        r.evidence = Some(Evidence {
            author: "A".into(),
            holder: "B".into(),
            source: "file:///document".into(),
            license: "L".into(),
            license_url: "https://example.org/license".into(),
            constraints: "C".into(),
            modifications: "Nessuna".into(),
        });
        assert!(r.validate().is_err());
        r.evidence.as_mut().unwrap().source = "https://example.org/works/1".into();
        assert!(r.validate().is_ok());
        r.evidence.as_mut().unwrap().holder.clear();
        assert!(r.validate().is_err());
    }
}
