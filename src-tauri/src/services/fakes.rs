use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::domain::layout::test_layouts::{english, hebrew};
use crate::domain::layout::{KeyboardLayout, LanguageId};
use crate::domain::{Hotkey, Interception, Settings, ShortcutId};
use crate::error::{AppError, AppResult};
use crate::services::ports::{
    Autostart, FolderOpener, HotkeyRegistrar, KeyboardLayouts, LoadedSettings, SettingsStore,
    SystemHotkeyInterceptor, TextOutput, TextSelection,
};

pub const FAKE_SETTINGS_FOLDER: &str = "C:\\settings";

pub struct FakeFolderOpener {
    opened: Mutex<Vec<PathBuf>>,
}

impl FakeFolderOpener {
    pub fn new() -> Self {
        Self {
            opened: Mutex::new(Vec::new()),
        }
    }

    pub fn opened(&self) -> Vec<PathBuf> {
        self.opened.lock().unwrap().clone()
    }
}

impl FolderOpener for FakeFolderOpener {
    fn open(&self, folder: &Path) -> AppResult<()> {
        self.opened.lock().unwrap().push(folder.to_owned());
        Ok(())
    }
}

pub struct FakeAutostart {
    is_enabled: Mutex<Option<bool>>,
    is_failing: bool,
}

impl FakeAutostart {
    pub fn new() -> Self {
        Self {
            is_enabled: Mutex::new(None),
            is_failing: false,
        }
    }

    pub fn failing() -> Self {
        Self {
            is_failing: true,
            ..Self::new()
        }
    }

    pub fn is_enabled(&self) -> Option<bool> {
        *self.is_enabled.lock().unwrap()
    }
}

impl Autostart for FakeAutostart {
    fn set_enabled(&self, is_enabled: bool) -> AppResult<()> {
        if self.is_failing {
            return Err(AppError::Platform("autostart unavailable".to_owned()));
        }
        *self.is_enabled.lock().unwrap() = Some(is_enabled);
        Ok(())
    }
}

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

pub struct FakeInterceptor {
    interceptions: Mutex<Vec<Interception>>,
    is_failing: bool,
}

impl FakeInterceptor {
    pub fn new() -> Self {
        Self {
            interceptions: Mutex::new(Vec::new()),
            is_failing: false,
        }
    }

    pub fn failing() -> Self {
        Self {
            is_failing: true,
            ..Self::new()
        }
    }

    pub fn interceptions(&self) -> Vec<Interception> {
        self.interceptions.lock().unwrap().clone()
    }
}

impl SystemHotkeyInterceptor for FakeInterceptor {
    fn set_interceptions(&self, interceptions: Vec<Interception>) -> AppResult<()> {
        if self.is_failing && !interceptions.is_empty() {
            return Err(AppError::Platform("keyboard hook unavailable".to_owned()));
        }
        *self.interceptions.lock().unwrap() = interceptions;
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
        Ok(LoadedSettings::fresh(self.saved().unwrap_or_default()))
    }

    fn save(&self, settings: &Settings) -> AppResult<()> {
        if self.is_failing {
            return Err(AppError::Storage("disk full".to_owned()));
        }
        *self.saved.lock().unwrap() = Some(settings.clone());
        Ok(())
    }

    fn folder(&self) -> AppResult<PathBuf> {
        if self.is_failing {
            return Err(AppError::Storage("disk full".to_owned()));
        }
        Ok(PathBuf::from(FAKE_SETTINGS_FOLDER))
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

pub struct FakeSelection {
    selected: Option<String>,
    replaced: Mutex<Vec<String>>,
}

impl FakeSelection {
    pub fn with(selected: Option<&str>) -> Self {
        Self {
            selected: selected.map(str::to_owned),
            replaced: Mutex::new(Vec::new()),
        }
    }

    pub fn replaced(&self) -> Vec<String> {
        self.replaced.lock().unwrap().clone()
    }
}

impl TextSelection for FakeSelection {
    fn read(&self) -> AppResult<Option<String>> {
        Ok(self.selected.clone())
    }

    fn replace(&self, text: &str) -> AppResult<()> {
        self.replaced.lock().unwrap().push(text.to_owned());
        Ok(())
    }
}

pub struct FakeLayouts {
    activated: Mutex<Vec<LanguageId>>,
}

impl FakeLayouts {
    pub fn new() -> Self {
        Self {
            activated: Mutex::new(Vec::new()),
        }
    }

    pub fn activated(&self) -> Vec<LanguageId> {
        self.activated.lock().unwrap().clone()
    }
}

impl KeyboardLayouts for FakeLayouts {
    fn conversion_pair(&self) -> AppResult<(KeyboardLayout, KeyboardLayout)> {
        Ok((english(), hebrew()))
    }

    fn activate(&self, language: LanguageId) -> AppResult<()> {
        self.activated.lock().unwrap().push(language);
        Ok(())
    }
}
