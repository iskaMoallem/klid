use std::path::{Path, PathBuf};

use crate::domain::layout::{KeyboardLayout, LanguageId};
use crate::domain::{Hotkey, Interception, Settings, ShortcutId, TaskbarTheme};
use crate::error::AppResult;

#[derive(Debug)]
pub struct LoadedSettings {
    pub settings: Settings,
    pub corrupt_backup: Option<PathBuf>,
    pub newer_version: Option<u32>,
}

impl LoadedSettings {
    #[must_use]
    pub const fn fresh(settings: Settings) -> Self {
        Self {
            settings,
            corrupt_backup: None,
            newer_version: None,
        }
    }
}

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> AppResult<LoadedSettings>;
    fn save(&self, settings: &Settings) -> AppResult<()>;
    fn folder(&self) -> AppResult<PathBuf>;
}

pub trait FolderOpener: Send + Sync {
    fn open(&self, folder: &Path) -> AppResult<()>;
}

pub trait Autostart: Send + Sync {
    fn set_enabled(&self, is_enabled: bool) -> AppResult<()>;
}

pub trait HotkeyRegistrar: Send + Sync {
    fn register(&self, hotkey: Hotkey, shortcut_id: ShortcutId) -> AppResult<()>;
    fn unregister(&self, hotkey: Hotkey) -> AppResult<()>;
}

pub trait SystemHotkeyInterceptor: Send + Sync {
    fn set_interceptions(&self, interceptions: Vec<Interception>) -> AppResult<()>;
}

pub trait TextOutput: Send + Sync {
    fn send_text(&self, text: &str) -> AppResult<()>;
}

pub trait TextSelection: Send + Sync {
    fn read(&self) -> AppResult<Option<String>>;
    fn replace(&self, text: &str) -> AppResult<()>;
}

pub trait KeyboardLayouts: Send + Sync {
    fn conversion_pair(&self) -> AppResult<(KeyboardLayout, KeyboardLayout)>;
    fn activate(&self, language: LanguageId) -> AppResult<()>;
}

pub type TaskbarThemeListener = Box<dyn Fn(TaskbarTheme) + Send>;

pub trait TaskbarThemeSource: Send + Sync {
    fn current(&self) -> TaskbarTheme;
    fn watch(&self, on_change: TaskbarThemeListener) -> AppResult<()>;
}
