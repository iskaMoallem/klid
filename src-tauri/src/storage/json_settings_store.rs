use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::domain::Settings;
use crate::error::{AppError, AppResult};
use crate::services::ports::{LoadedSettings, SettingsStore};
use crate::storage::{migration, unsupported_actions};

const FILE_NAME: &str = "settings.json";

pub struct JsonSettingsStore {
    directory: PathBuf,
}

impl JsonSettingsStore {
    pub fn in_directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    fn path(&self) -> PathBuf {
        self.directory.join(FILE_NAME)
    }

    fn read(&self) -> AppResult<Option<String>> {
        match fs::read_to_string(self.path()) {
            Ok(contents) => Ok(Some(contents)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(AppError::storage(&error)),
        }
    }

    fn newer_version_on_disk(&self) -> Option<u32> {
        let contents = fs::read_to_string(self.path()).ok()?;
        migration::newer_version(&serde_json::from_str(&contents).ok()?)
    }

    fn recover_from_corrupt_file(&self) -> AppResult<LoadedSettings> {
        let backup = self
            .back_up_corrupt_file()
            .map_err(|error| AppError::storage(&error))?;
        Ok(LoadedSettings {
            corrupt_backup: Some(backup),
            ..LoadedSettings::fresh(Settings::default())
        })
    }

    fn back_up_corrupt_file(&self) -> io::Result<PathBuf> {
        let backup = self.directory.join(format!(
            "settings.corrupt-{}.json",
            milliseconds_since_epoch()
        ));
        fs::rename(self.path(), &backup)?;
        Ok(backup)
    }
}

impl SettingsStore for JsonSettingsStore {
    fn load(&self) -> AppResult<LoadedSettings> {
        let Some(contents) = self.read()? else {
            return Ok(LoadedSettings::fresh(Settings::default()));
        };
        let Ok(document) = serde_json::from_str::<Value>(&contents) else {
            return self.recover_from_corrupt_file();
        };
        if let Some(version) = migration::newer_version(&document) {
            let readable = serde_json::from_value(unsupported_actions::wrap(document));
            return Ok(LoadedSettings {
                newer_version: Some(version),
                ..LoadedSettings::fresh(readable.unwrap_or_default())
            });
        }
        let current = unsupported_actions::wrap(migration::migrate(document));
        match serde_json::from_value(current) {
            Ok(settings) => Ok(LoadedSettings::fresh(settings)),
            Err(_) => self.recover_from_corrupt_file(),
        }
    }

    fn folder(&self) -> AppResult<PathBuf> {
        fs::create_dir_all(&self.directory).map_err(|error| AppError::storage(&error))?;
        Ok(self.directory.clone())
    }

    fn save(&self, settings: &Settings) -> AppResult<()> {
        if let Some(version) = self.newer_version_on_disk() {
            return Err(AppError::NewerSettings(version));
        }
        let document = serde_json::to_value(settings).map_err(|error| AppError::storage(&error))?;
        let json = serde_json::to_vec_pretty(&unsupported_actions::unwrap(document))
            .map_err(|error| AppError::storage(&error))?;
        fs::create_dir_all(&self.directory).map_err(|error| AppError::storage(&error))?;
        write_atomically(&self.path(), &json).map_err(|error| AppError::storage(&error))
    }
}

fn write_atomically(path: &Path, contents: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(contents)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}

fn milliseconds_since_epoch() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};

    use super::JsonSettingsStore;
    use crate::domain::{Action, Settings, Shortcut, ShortcutId};
    use crate::error::AppError;
    use crate::services::ports::SettingsStore;

    fn sample_settings() -> Settings {
        Settings {
            shortcuts: vec![Shortcut {
                id: ShortcutId::generate(),
                label: "מייל".to_owned(),
                hotkey: "Ctrl+Shift+Digit2".parse().unwrap(),
                action: Action::PasteText {
                    text: "me@example.com".to_owned(),
                },
                is_enabled: true,
                overrides_system: false,
            }],
            ..Settings::default()
        }
    }

    #[test]
    fn missing_file_yields_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        let loaded = store.load().unwrap();

        assert_eq!(loaded.settings, Settings::default());
        assert!(loaded.corrupt_backup.is_none());
    }

    #[test]
    fn saved_settings_load_identically() {
        let directory = tempfile::tempdir().unwrap();
        let store = JsonSettingsStore::in_directory(directory.path().join("nested"));
        let settings = sample_settings();

        store.save(&settings).unwrap();

        assert_eq!(store.load().unwrap().settings, settings);
    }

    #[test]
    fn save_leaves_no_temporary_file() {
        let directory = tempfile::tempdir().unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        store.save(&sample_settings()).unwrap();
        store.save(&Settings::default()).unwrap();

        let names: Vec<_> = fs::read_dir(directory.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["settings.json"]);
    }

    #[test]
    fn corrupt_file_is_backed_up_and_defaults_are_returned() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        fs::write(&settings_path, "{ not json").unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        let loaded = store.load().unwrap();

        assert_eq!(loaded.settings, Settings::default());
        let backup = loaded.corrupt_backup.unwrap();
        assert_eq!(fs::read_to_string(backup).unwrap(), "{ not json");
        assert!(!settings_path.exists());
    }

    #[test]
    fn the_folder_is_created_when_it_is_asked_for() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().join("com.klid.app");
        let store = JsonSettingsStore::in_directory(&folder);

        assert_eq!(store.folder().unwrap(), folder);
        assert!(folder.is_dir());
    }

    #[test]
    fn a_version_1_file_is_migrated_on_load() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(
            directory.path().join("settings.json"),
            r#"{
                "version": 1,
                "shortcuts": [{
                    "id": "fada6093-4e98-4d90-b476-f43ce9e09504",
                    "label": "מייל",
                    "hotkey": "Ctrl+Shift+Digit2",
                    "action": { "type": "pasteText", "text": "me@example.com" },
                    "isEnabled": true
                }],
                "hasCompletedOnboarding": true,
                "launchAtLogin": false
            }"#,
        )
        .unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        let settings = store.load().unwrap().settings;

        assert_eq!(settings.version, Settings::CURRENT_VERSION);
        assert_eq!(settings.shortcuts.len(), 1);
        assert!(settings.preferences.onboarding_completed);
        assert!(!settings.preferences.launch_at_startup);
    }

    #[test]
    fn a_file_from_a_newer_version_is_loaded_but_never_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        let newer = r#"{ "version": 99, "shortcuts": [], "futureField": true }"#;
        fs::write(&settings_path, newer).unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        let loaded = store.load().unwrap();
        let error = store.save(&sample_settings()).unwrap_err();

        assert_eq!(loaded.newer_version, Some(99));
        assert!(loaded.corrupt_backup.is_none());
        assert!(matches!(error, AppError::NewerSettings(99)));
        assert_eq!(fs::read_to_string(settings_path).unwrap(), newer);
    }

    #[test]
    fn an_unknown_shortcut_is_written_back_exactly_as_it_was() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        let unknown = json!({
            "id": "9b0f2c1e-5d4a-4f7b-8e3c-2a1d0c9b8a7f",
            "label": "פתקים",
            "hotkey": "Ctrl+Alt+KeyN",
            "action": { "type": "openApp", "path": "C:\\notes.exe", "arguments": ["--new"] },
            "isEnabled": true,
            "overridesSystem": false
        });
        let mut original = serde_json::to_value(Settings::default()).unwrap();
        original["shortcuts"] = json!([unknown]);
        fs::write(&settings_path, original.to_string()).unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        let mut settings = store.load().unwrap().settings;
        assert!(!settings.shortcuts[0].action.is_supported());
        settings.shortcuts.extend(sample_settings().shortcuts);
        store.save(&settings).unwrap();

        let written: Value = serde_json::from_slice(&fs::read(settings_path).unwrap()).unwrap();
        assert_eq!(written["shortcuts"][0], unknown);
        assert_eq!(written["shortcuts"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn an_unknown_shortcut_survives_a_load_and_save_unchanged() {
        let directory = tempfile::tempdir().unwrap();
        let settings_path = directory.path().join("settings.json");
        let mut original = serde_json::to_value(sample_settings()).unwrap();
        original["shortcuts"][0]["action"] = json!({ "type": "openApp", "path": "C:\\a.exe" });
        fs::write(&settings_path, original.to_string()).unwrap();
        let store = JsonSettingsStore::in_directory(directory.path());

        store.save(&store.load().unwrap().settings).unwrap();

        let written: Value = serde_json::from_slice(&fs::read(settings_path).unwrap()).unwrap();
        assert_eq!(written, original);
    }
}
