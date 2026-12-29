//! Riporta soltanto campi sconosciuti al modello di partenza.
//! Le liste editoriali sono associate per ID, mai per posizione.
use serde_json::Value;

pub(super) fn preserve(raw: &Value, known: &Value, next: &mut Value) {
    match (raw, known, next) {
        (Value::Object(source), Value::Object(model), Value::Object(output)) => {
            for (key, original) in source {
                match (model.get(key), output.get_mut(key)) {
                    (None, None) => {
                        output.insert(key.clone(), original.clone());
                    }
                    (Some(base), Some(target)) => preserve(original, base, target),
                    _ => {}
                }
            }
        }
        (Value::Array(source), Value::Array(model), Value::Array(output)) => {
            for target in output {
                let Some(id) = target.get("id").and_then(Value::as_str) else {
                    continue;
                };
                let original = source.iter().find(|item| item["id"] == id);
                let base = model.iter().find(|item| item["id"] == id);
                if let (Some(original), Some(base)) = (original, base) {
                    preserve(original, base, target);
                }
            }
        }
        _ => {}
    }
}

#[test]
fn extension_follows_identity_without_restoring_deleted_content() {
    use serde_json::json;
    let raw = json!([{"id":"a","label":"old","extra":3},{"id":"b","extra":9}]);
    let known = json!([{"id":"a","label":"old"},{"id":"b"}]);
    let mut next = json!([{"id":"b"},{"id":"c"},{"id":"a"}]);
    preserve(&raw, &known, &mut next);
    assert_eq!(
        next,
        json!([{"id":"b","extra":9},{"id":"c"},{"id":"a","extra":3}])
    );
}

/// Applica solo le differenze del modello. Una deserializzazione con valori
/// predefiniti non deve materializzare campi assenti nei documenti storici.
pub(super) fn delta(raw: &Value, before: &Value, after: &Value) -> Value {
    if before == after {
        return raw.clone();
    }
    match (raw, before, after) {
        (Value::Object(source), Value::Object(old), Value::Object(new)) => {
            let mut out = source.clone();
            for key in old.keys() {
                if !new.contains_key(key) {
                    out.remove(key);
                }
            }
            for (key, value) in new {
                if old.get(key) == Some(value) {
                    continue;
                }
                let next = match (source.get(key), old.get(key)) {
                    (Some(raw), Some(base)) => delta(raw, base, value),
                    _ => value.clone(),
                };
                out.insert(key.clone(), next);
            }
            Value::Object(out)
        }
        (Value::Array(source), Value::Array(old), Value::Array(new)) => Value::Array(
            new.iter()
                .map(|item| {
                    if let Some(id) = item.get("id").and_then(Value::as_str) {
                        if let (Some(raw), Some(base)) = (
                            source.iter().find(|e| e["id"] == id),
                            old.iter().find(|e| e["id"] == id),
                        ) {
                            return delta(raw, base, item);
                        }
                    }
                    item.clone()
                })
                .collect(),
        ),
        _ => after.clone(),
    }
}

#[test]
fn delta_keeps_implicit_defaults_and_extensions() {
    use serde_json::json;
    let raw = json!([{"id":"a","style":{"extra":3}}]);
    let known = json!([{"id":"a","style":{"size":1,"color":"blue"},"locked":false}]);
    let next = json!([{"id":"a","style":{"size":1,"color":"red"},"locked":false}]);
    assert_eq!(
        delta(&raw, &known, &next),
        json!([{"id":"a","style":{"extra":3,"color":"red"}}])
    );
}
