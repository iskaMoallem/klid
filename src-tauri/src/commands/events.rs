use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, Event)]
pub struct WindowHidden;
