use std::path::PathBuf;

use crate::domain::{Hotkey, Settings, ShortcutId};
use crate::error::AppResult;

#[derive(Debug)]
pub struct LoadedSettings {
    pub settings: Settings,
    pub corrupt_backup: Option<PathBuf>,
}

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> AppResult<LoadedSettings>;
    fn save(&self, settings: &Settings) -> AppResult<()>;
}

pub trait HotkeyRegistrar: Send + Sync {
    fn register(&self, hotkey: Hotkey, shortcut_id: ShortcutId) -> AppResult<()>;
    fn unregister(&self, hotkey: Hotkey) -> AppResult<()>;
}

pub trait TextOutput: Send + Sync {
    fn send_text(&self, text: &str) -> AppResult<()>;
}
