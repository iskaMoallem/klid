use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::domain::Hotkey;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, Event)]
pub struct WindowHidden;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, Event)]
pub struct SystemShortcutRecorded {
    pub hotkey: Hotkey,
}
