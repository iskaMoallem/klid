use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::Settings;
use crate::error::{AppError, AppResult};
use crate::services::ports::{LoadedSettings, SettingsStore};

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
        let contents = match fs::read_to_string(self.path()) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(LoadedSettings {
                    settings: Settings::default(),
                    corrupt_backup: None,
                });
            }
            Err(error) => return Err(AppError::storage(&error)),
        };

        match serde_json::from_str(&contents) {
            Ok(settings) => Ok(LoadedSettings {
                settings,
                corrupt_backup: None,
            }),
            Err(_) => Ok(LoadedSettings {
                settings: Settings::default(),
                corrupt_backup: Some(
                    self.back_up_corrupt_file()
                        .map_err(|error| AppError::storage(&error))?,
                ),
            }),
        }
    }

    fn save(&self, settings: &Settings) -> AppResult<()> {
        let json =
            serde_json::to_vec_pretty(settings).map_err(|error| AppError::storage(&error))?;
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

    use super::JsonSettingsStore;
    use crate::domain::{Action, Settings, Shortcut, ShortcutId};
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
            }],
            has_completed_onboarding: true,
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
}
