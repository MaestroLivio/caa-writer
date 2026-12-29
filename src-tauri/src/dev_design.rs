//! Modifiche grafiche circoscritte a una pagina dell'editor universale.
use crate::{dev_library, engine::Engine, export::caadoc, universal};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Design {
    path: String,
    page: String,
    ids: Vec<String>,
    style: Value,
}

#[derive(Clone, Copy)]
enum Field {
    Color,
    Size(f64, f64),
    Flag,
    Border,
}

const FIELDS: &[(&str, Field)] = &[
    ("background", Field::Color),
    ("color", Field::Color),
    ("border_color", Field::Color),
    ("border_width", Field::Size(0., 20.)),
    ("border_radius", Field::Size(0., 20.)),
    ("padding_mm", Field::Size(0., 20.)),
    ("font_size", Field::Size(1., 40.)),
    ("bold", Field::Flag),
    ("italic", Field::Flag),
    ("underline", Field::Flag),
    ("border_style", Field::Border),
];
const BORDERS: [&str; 4] = ["", "solid", "dashed", "dotted"];

pub(crate) fn style_schema() -> Value {
    let mut fields = json!({});
    for &(key, field) in FIELDS {
        fields[key] = match field {
            Field::Color => json!({"type":"string","pattern":"^(transparent|#[a-fA-F0-9]{6})$"}),
            Field::Size(min, max) => json!({"type":"number","minimum":min,"maximum":max}),
            Field::Flag => json!({"type":"boolean"}),
            Field::Border => json!({"type":"string","enum":BORDERS}),
        };
    }
    json!({"type":"object","properties":fields,"additionalProperties":false,"minProperties":1})
}

fn validate_style(style: &Value) -> Result<(), String> {
    let fields = style
        .as_object()
        .filter(|v| !v.is_empty())
        .ok_or("Stile vuoto")?;
    for (field, value) in fields {
        let valid = match FIELDS.iter().find(|(k, _)| *k == field).map(|(_, f)| *f) {
            Some(Field::Color) => value.as_str().is_some_and(|s| {
                s == "transparent"
                    || (s.len() == 7
                        && s.starts_with('#')
                        && s[1..].bytes().all(|b| b.is_ascii_hexdigit()))
            }),
            Some(Field::Size(lo, hi)) => value.as_f64().is_some_and(|n| (lo..=hi).contains(&n)),
            Some(Field::Flag) => value.is_boolean(),
            Some(Field::Border) => value.as_str().is_some_and(|s| BORDERS.contains(&s)),
            None => false,
        };
        if !valid {
            return Err(format!(
                "Campo di stile non ammesso o valore errato: {field}"
            ));
        }
    }
    Ok(())
}

pub(crate) const STALE: &str = "Documento o proposta cambiati. Riapri il materiale e ripeti l’anteprima.";

pub fn run(engine: &Engine, params: &Value, commit: bool) -> Result<Value, String> {
    let resources = &engine.paths.resources_dir;
    if !commit {
        return review(resources, params, false);
    }
    let path = params["path"].as_str().ok_or("Serve path")?;
    let preview = review(resources, params, false)?;
    if preview["revision"] != params["revision"] {
        return Err(STALE.into());
    }
    if preview["changes"].as_array().is_some_and(Vec::is_empty) {
        return Ok(preview);
    }
    let (id, mut result) =
        dev_library::generation::publish(resources, "style", vec![path.into()], None, |stage| {
            review(stage, params, true)
        })?;
    result["generation"] = json!(id);
    Ok(result)
}

fn review(resources: &std::path::Path, params: &Value, commit: bool) -> Result<Value, String> {
    let design: Design = serde_json::from_value(params.clone()).map_err(|e| e.to_string())?;
    validate_style(&design.style)?;
    if !(1..=500).contains(&design.ids.len()) {
        return Err("Indicare da 1 a 500 elementi".into());
    }
    let (path, preview) = dev_library::design_paths(resources, &design.path)?;
    let revision = || -> Result<String, String> {
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        hash.update(dev_library::generation::current(resources)?);
        hash.update(Sha256::digest(bytes));
        hash.update(json!([design.path, design.page, design.ids, design.style]).to_string());
        Ok(format!("{:x}", hash.finalize()))
    };
    let token = revision()?;
    if commit && params.get("revision").and_then(Value::as_str) != Some(token.as_str()) {
        return Err(STALE.into());
    }
    let loaded = caadoc::load(&path)?;
    if !loaded.warnings.is_empty() {
        return Err(loaded.warnings.join(", "));
    }
    let mut raw = loaded
        .universal
        .clone()
        .ok_or("Serve un documento universale")?;
    let doc: universal::UniversalDocument =
        serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    let (result, mut draft) = propose(&doc, &design.page, &design.ids, &design.style)?;
    let page = doc
        .pages
        .iter()
        .position(|p| p.id == design.page)
        .ok_or("Pagina inesistente")?;
    let changes = draft["changes"].as_array().ok_or("Differenze assenti")?;
    for change in changes {
        let index = doc.pages[page]
            .elements
            .iter()
            .position(|el| change["id"].as_str() == Some(el.id.as_str()))
            .ok_or("Elemento inesistente")?;
        let after = &change["after"];
        for key in design.style.as_object().ok_or("Stile assente")?.keys() {
            raw["pages"][page]["elements"][index]["style"][key] = after[key].clone();
        }
    }
    if commit && !changes.is_empty() {
        raw["updated_at"] = json!(result.document.updated_at);
        let svg = crate::universal_build::preview_svg(&result.document)?;
        if revision()? != token {
            return Err("Documento cambiato durante la modifica".into());
        }
        caadoc::save_editor(&path, &path, loaded, raw, Vec::new())?;
        std::fs::write(preview, svg)
            .map_err(|e| format!("Documento salvato, anteprima da rigenerare: {e}"))?;
    }
    draft["saved"] = json!(commit && !changes.is_empty());
    draft["revision"] = json!(token);
    Ok(draft)
}

pub(crate) fn propose(
    doc: &universal::UniversalDocument,
    page_id: &str,
    ids: &[String],
    style: &Value,
) -> Result<(universal::ApplyResult, Value), String> {
    validate_style(style)?;
    if !(1..=500).contains(&ids.len()) {
        return Err("Indicare da 1 a 500 elementi".into());
    }
    universal::validate(doc)?;
    let page = doc
        .pages
        .iter()
        .position(|p| p.id == page_id)
        .ok_or("Pagina inesistente")?;
    let mut indices = Vec::new();
    let mut commands = Vec::new();
    for id in ids {
        let index = doc.pages[page]
            .elements
            .iter()
            .position(|el| el.id == *id)
            .ok_or_else(|| format!("Elemento inesistente: {id}"))?;
        if indices.contains(&index) || doc.pages[page].elements[index].locked {
            return Err(format!("Elemento duplicato o bloccato: {id}"));
        }
        indices.push(index);
        commands.push(universal::DocumentCommand::SetStyle {
            page: page_id.to_owned(),
            id: id.clone(),
            style: style.clone(),
        });
    }
    let result = universal::apply_transaction(doc, &commands)?;
    universal::validate(&result.document)?;
    let mut changes = Vec::new();
    for index in indices {
        let element = &result.document.pages[page].elements[index];
        let before = serde_json::to_value(&doc.pages[page].elements[index].style)
            .map_err(|e| e.to_string())?;
        let after = serde_json::to_value(&element.style).map_err(|e| e.to_string())?;
        if before == after {
            continue;
        }
        changes.push(json!({"id":element.id,"before":before,"after":after}));
    }
    let before = doc.render()?;
    let draft = json!({"changes":changes,"commands":commands,"before_svg":universal::render_page_svg(before.pages.get(page).ok_or("Pagina non renderizzata")?),
        "svg":universal::render_page_svg(result.rendered.pages.get(page).ok_or("Pagina non renderizzata")?)});
    Ok((result, draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_design_fields() {
        assert!(validate_style(&json!({"background":"#173e58","bold":true})).is_ok());
        for v in [
            json!({}),
            json!({"color":"url(x)"}),
            json!({"locked":false}),
            json!({"font_size":0}),
        ] {
            assert!(validate_style(&v).is_err());
        }
    }
}
