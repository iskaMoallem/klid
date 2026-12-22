use serde_json::{Map, Value};

const SUPPORTED_TYPES: [&str; 2] = ["pasteText", "fixLayout"];
const UNSUPPORTED_TYPE: &str = "unsupported";

pub fn wrap(document: Value) -> Value {
    map_actions(document, wrap_action)
}

pub fn unwrap(document: Value) -> Value {
    map_actions(document, unwrap_action)
}

fn map_actions(mut document: Value, change: fn(Value) -> Value) -> Value {
    let shortcuts = document
        .get_mut("shortcuts")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten();
    for action in shortcuts.filter_map(|shortcut| shortcut.get_mut("action")) {
        *action = change(action.take());
    }
    document
}

fn wrap_action(action: Value) -> Value {
    match type_of(&action) {
        Some(action_type) if !SUPPORTED_TYPES.contains(&action_type) => {
            unsupported(action.to_string())
        }
        _ => action,
    }
}

fn unwrap_action(action: Value) -> Value {
    if type_of(&action) != Some(UNSUPPORTED_TYPE) {
        return action;
    }
    action
        .get("original")
        .and_then(Value::as_str)
        .and_then(|original| serde_json::from_str(original).ok())
        .unwrap_or(action)
}

fn type_of(action: &Value) -> Option<&str> {
    action.get("type").and_then(Value::as_str)
}

fn unsupported(original: String) -> Value {
    Value::Object(Map::from_iter([
        ("type".to_owned(), Value::from(UNSUPPORTED_TYPE)),
        ("original".to_owned(), Value::from(original)),
    ]))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{SUPPORTED_TYPES, unwrap, wrap};
    use crate::domain::Action;

    fn with_action(action: &Value) -> Value {
        json!({ "version": 2, "shortcuts": [{ "label": "x", "action": action }] })
    }

    fn future_action() -> Value {
        json!({ "type": "openApp", "path": "C:\\notes.exe", "arguments": ["--new"] })
    }

    #[test]
    fn the_supported_types_match_the_supported_actions() {
        let supported = [
            Action::PasteText {
                text: String::new(),
            },
            Action::FixLayout {
                switch_language: false,
            },
        ];

        let types: Vec<Value> = supported
            .iter()
            .map(|action| serde_json::to_value(action).unwrap()["type"].take())
            .collect();

        assert_eq!(types, SUPPORTED_TYPES.map(Value::from));
    }

    #[test]
    fn a_supported_action_is_left_alone() {
        let document = with_action(&json!({ "type": "pasteText", "text": "hi" }));
        assert_eq!(wrap(document.clone()), document);
        assert_eq!(unwrap(document.clone()), document);
    }

    #[test]
    fn an_unknown_action_is_wrapped_and_unwrapped_back() {
        let document = with_action(&future_action());

        let wrapped = wrap(document.clone());

        assert_eq!(wrapped["shortcuts"][0]["action"]["type"], "unsupported");
        assert_eq!(unwrap(wrapped), document);
    }

    #[test]
    fn an_unknown_action_loads_as_unsupported() {
        let action: Action = serde_json::from_value(
            wrap(with_action(&future_action()))["shortcuts"][0]["action"].take(),
        )
        .unwrap();
        assert!(!action.is_supported());
    }
}
