use serde_json::{Map, Value};

use crate::domain::Settings;

type Migration = fn(Value) -> Value;

const MIGRATIONS: [Migration; 2] = [version_1_to_2, version_2_to_3];

const FIRST_VERSION: u32 = 1;

fn version_of(document: &Value) -> u32 {
    document
        .get("version")
        .and_then(Value::as_u64)
        .map_or(FIRST_VERSION, |version| {
            u32::try_from(version).unwrap_or(u32::MAX)
        })
}

pub fn newer_version(document: &Value) -> Option<u32> {
    let version = version_of(document);
    (version > Settings::CURRENT_VERSION).then_some(version)
}

pub fn migrate(document: Value) -> Value {
    let version = version_of(&document);
    MIGRATIONS
        .iter()
        .zip(FIRST_VERSION..)
        .filter(|&(_, from)| from >= version)
        .fold(document, |document, (migration, _)| migration(document))
}

fn version_1_to_2(document: Value) -> Value {
    let Value::Object(mut fields) = document else {
        return document;
    };
    let mut preferences = version_2_default_preferences();
    move_field(
        &mut fields,
        "hasCompletedOnboarding",
        &mut preferences,
        "onboardingCompleted",
    );
    move_field(
        &mut fields,
        "launchAtLogin",
        &mut preferences,
        "launchAtStartup",
    );
    fields.insert("preferences".to_owned(), Value::Object(preferences));
    fields.insert("version".to_owned(), Value::from(2));
    Value::Object(fields)
}

fn version_2_to_3(document: Value) -> Value {
    let Value::Object(mut fields) = document else {
        return document;
    };
    if let Some(Value::Array(shortcuts)) = fields.get_mut("shortcuts") {
        shortcuts
            .iter_mut()
            .filter_map(Value::as_object_mut)
            .for_each(|shortcut| {
                shortcut
                    .entry("overridesSystem")
                    .or_insert(Value::Bool(false));
            });
    }
    fields.insert("version".to_owned(), Value::from(3));
    Value::Object(fields)
}

fn version_2_default_preferences() -> Map<String, Value> {
    Map::from_iter([
        ("launchAtStartup".to_owned(), Value::from(true)),
        ("notifyOnClose".to_owned(), Value::from(true)),
        ("theme".to_owned(), Value::from("system")),
        ("onboardingCompleted".to_owned(), Value::from(false)),
    ])
}

fn move_field(
    from: &mut Map<String, Value>,
    old_name: &str,
    to: &mut Map<String, Value>,
    new_name: &str,
) {
    if let Some(value) = from.remove(old_name) {
        to.insert(new_name.to_owned(), value);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{FIRST_VERSION, MIGRATIONS, migrate, version_1_to_2, version_2_to_3, version_of};
    use crate::domain::preferences::Theme;
    use crate::domain::{Preferences, Settings};

    fn version_1_document() -> serde_json::Value {
        json!({
            "version": 1,
            "shortcuts": [],
            "hasCompletedOnboarding": true,
            "launchAtLogin": false
        })
    }

    #[test]
    fn every_version_before_the_current_one_has_a_migration() {
        let last_migrated_from = FIRST_VERSION + u32::try_from(MIGRATIONS.len()).unwrap();
        assert_eq!(last_migrated_from, Settings::CURRENT_VERSION);
    }

    #[test]
    fn a_document_without_version_is_the_first_version() {
        assert_eq!(version_of(&json!({ "shortcuts": [] })), FIRST_VERSION);
    }

    #[test]
    fn version_1_moves_its_flags_into_preferences() {
        assert_eq!(
            version_1_to_2(version_1_document()),
            json!({
                "version": 2,
                "shortcuts": [],
                "preferences": {
                    "launchAtStartup": false,
                    "notifyOnClose": true,
                    "theme": "system",
                    "onboardingCompleted": true
                }
            })
        );
    }

    #[test]
    fn a_migrated_document_without_version_loads_with_default_preferences_for_new_fields() {
        let mut document = version_1_document();
        document.as_object_mut().unwrap().remove("version");

        let settings: Settings = serde_json::from_value(migrate(document)).unwrap();

        assert_eq!(settings.version, Settings::CURRENT_VERSION);
        assert_eq!(
            settings.preferences,
            Preferences {
                launch_at_startup: false,
                notify_on_close: true,
                theme: Theme::System,
                onboarding_completed: true,
            }
        );
    }

    #[test]
    fn version_2_defaults_match_the_default_preferences() {
        assert_eq!(
            serde_json::Value::Object(super::version_2_default_preferences()),
            serde_json::to_value(Preferences::default()).unwrap()
        );
    }

    #[test]
    fn version_2_shortcuts_do_not_override_windows() {
        let shortcut = json!({
            "id": "6b1f7e32-1c0a-4d4e-9d6a-5f0b8f3c2a11",
            "label": "Email",
            "hotkey": "Ctrl+Alt+KeyE",
            "action": { "type": "pasteText", "text": "me@example.com" },
            "isEnabled": true
        });
        let mut migrated_shortcut = shortcut.clone();
        migrated_shortcut["overridesSystem"] = json!(false);

        let migrated = version_2_to_3(json!({ "version": 2, "shortcuts": [shortcut] }));

        assert_eq!(
            migrated,
            json!({ "version": 3, "shortcuts": [migrated_shortcut] })
        );
    }

    #[test]
    fn a_current_document_is_left_unchanged() {
        let current = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(migrate(current.clone()), current);
    }
}
