use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use crate::domain::{Hotkey, Settings, ShortcutId};
use crate::error::{AppError, AppResult};
use crate::services::ports::{HotkeyRegistrar, LoadedSettings, SettingsStore, TextOutput};

pub struct FakeRegistrar {
    registered: Mutex<HashMap<Hotkey, ShortcutId>>,
    taken_by_other_programs: HashSet<Hotkey>,
}

impl FakeRegistrar {
    pub fn new() -> Self {
        Self {
            registered: Mutex::new(HashMap::new()),
            taken_by_other_programs: HashSet::new(),
        }
    }

    pub fn with_taken(hotkey: Hotkey) -> Self {
        Self {
            taken_by_other_programs: HashSet::from([hotkey]),
            ..Self::new()
        }
    }

    pub fn registered(&self) -> HashMap<Hotkey, ShortcutId> {
        self.registered.lock().unwrap().clone()
    }
}

impl HotkeyRegistrar for FakeRegistrar {
    fn register(&self, hotkey: Hotkey, shortcut_id: ShortcutId) -> AppResult<()> {
        let mut registered = self.registered.lock().unwrap();
        if self.taken_by_other_programs.contains(&hotkey) || registered.contains_key(&hotkey) {
            return Err(AppError::HotkeyTaken(hotkey.to_string()));
        }
        registered.insert(hotkey, shortcut_id);
        Ok(())
    }

    fn unregister(&self, hotkey: Hotkey) -> AppResult<()> {
        self.registered.lock().unwrap().remove(&hotkey);
        Ok(())
    }
}

pub struct FakeStore {
    saved: Mutex<Option<Settings>>,
    is_failing: bool,
}

impl FakeStore {
    pub fn new() -> Self {
        Self {
            saved: Mutex::new(None),
            is_failing: false,
        }
    }

    pub fn failing() -> Self {
        Self {
            is_failing: true,
            ..Self::new()
        }
    }

    pub fn saved(&self) -> Option<Settings> {
        self.saved.lock().unwrap().clone()
    }
}

impl SettingsStore for FakeStore {
    fn load(&self) -> AppResult<LoadedSettings> {
        Ok(LoadedSettings {
            settings: self.saved().unwrap_or_default(),
            corrupt_backup: None,
        })
    }

    fn save(&self, settings: &Settings) -> AppResult<()> {
        if self.is_failing {
            return Err(AppError::Storage("disk full".to_owned()));
        }
        *self.saved.lock().unwrap() = Some(settings.clone());
        Ok(())
    }
}

pub struct FakeOutput {
    sent: Mutex<Vec<String>>,
}

impl FakeOutput {
    pub fn new() -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
        }
    }

    pub fn sent(&self) -> Vec<String> {
        self.sent.lock().unwrap().clone()
    }
}

impl TextOutput for FakeOutput {
    fn send_text(&self, text: &str) -> AppResult<()> {
        self.sent.lock().unwrap().push(text.to_owned());
        Ok(())
    }
}
