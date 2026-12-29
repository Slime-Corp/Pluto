//! The options of a model (reasoning, fast mode…), as the server describes them for each model, and
//! as a selection keeps them: a map by their ids (composer drafts), or `[{id, value}]` (settings).

use serde_json::{Value, json};

use crate::model::ModelSelection;

/// The value that `selection` gives the option `id`.
pub fn chosen(selection: &ModelSelection, id: &str) -> Option<Value> {
    match selection.options.as_ref()? {
        Value::Array(list) => list
            .iter()
            .find(|option| option["id"] == id)
            .map(|option| option["value"].clone()),
        map => map.get(id).cloned(),
    }
}

/// The value of an option that nobody chose (`descriptor` is the server's): null when it says none.
pub fn default(descriptor: &Value) -> Value {
    let current = &descriptor["currentValue"];
    if !current.is_null() || descriptor["type"] == "boolean" {
        return current.clone();
    }
    descriptor["options"]
        .as_array()
        .and_then(|options| options.iter().find(|o| o["isDefault"] == true))
        .map(|o| o["id"].clone())
        .unwrap_or(Value::Null)
}

/// `selection` with `value` for its option `id`, its options in the shape they had.
pub fn with(selection: &ModelSelection, id: &str, value: &Value) -> ModelSelection {
    let mut next = selection.clone();
    next.options = Some(match next.options.take() {
        Some(Value::Array(mut list)) => {
            match list.iter_mut().find(|option| option["id"] == id) {
                Some(option) => option["value"] = value.clone(),
                None => list.push(json!({"id": id, "value": value})),
            }
            Value::Array(list)
        }
        Some(mut map) if map.is_object() => {
            map[id] = value.clone();
            map
        }
        _ => json!({ id: value }),
    });
    next
}

/// `selection` as it is sent: a server refuses options that are null.
pub fn wire(selection: &ModelSelection) -> Value {
    let mut model = json!({"instanceId": selection.instance_id, "model": selection.model});
    if let Some(options) = &selection.options {
        model["options"] = options.clone();
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_the_current_value_then_the_option_marked() {
        let select = json!({"type": "select", "options": [
            {"id": "low"}, {"id": "medium", "isDefault": true}]});
        assert_eq!(default(&select), json!("medium"));
        let mut current = select.clone();
        current["currentValue"] = json!("low");
        assert_eq!(default(&current), json!("low"));
        assert!(default(&json!({"type": "boolean"})).is_null());
    }

    #[test]
    fn an_option_is_kept_in_the_shape_that_the_others_have() {
        let selection = |options: Option<Value>| ModelSelection {
            instance_id: "codex".into(),
            model: "m".into(),
            options,
        };
        for (before, after) in [
            (None, json!({"effort": "high"})),
            (Some(json!({"effort": "low"})), json!({"effort": "high"})),
            (
                Some(json!([{"id": "fast", "value": true}])),
                json!([{"id": "fast", "value": true}, {"id": "effort", "value": "high"}]),
            ),
        ] {
            let next = with(&selection(before), "effort", &json!("high"));
            assert_eq!(chosen(&next, "effort"), Some(json!("high")));
            assert_eq!(wire(&next)["options"], after);
        }
        assert_eq!(
            wire(&selection(None)),
            json!({"instanceId": "codex", "model": "m"})
        );
    }
}
