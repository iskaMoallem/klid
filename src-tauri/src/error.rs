use std::fmt::Display;

use serde::Serialize;
use specta::Type;

use crate::domain::HotkeyError;

#[derive(Debug, Clone, thiserror::Error, Serialize, Type)]
#[serde(tag = "kind", content = "detail")]
pub enum AppError {
    #[error("invalid hotkey: {0}")]
    InvalidHotkey(String),
    #[error("hotkey already used by another shortcut: {0}")]
    DuplicateHotkey(String),
    #[error("hotkey already taken by another program: {0}")]
    HotkeyTaken(String),
    #[error("hotkey is reserved for system and editing commands: {0}")]
    ReservedHotkey(String),
    #[error("shortcut not found: {0}")]
    ShortcutNotFound(String),
    #[error("keyboard layouts unavailable: {0}")]
    LayoutsUnavailable(String),
    #[error("this version of Klid does not support the shortcut's action")]
    UnsupportedAction,
    #[error("settings belong to a newer version of Klid: version {0}")]
    NewerSettings(u32),
    #[error("storage failure: {0}")]
    Storage(String),
    #[error("platform failure: {0}")]
    Platform(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn storage(error: &impl Display) -> Self {
        Self::Storage(error.to_string())
    }

    pub fn platform(error: &impl Display) -> Self {
        Self::Platform(error.to_string())
    }
}

impl From<HotkeyError> for AppError {
    fn from(error: HotkeyError) -> Self {
        Self::InvalidHotkey(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;
    use crate::domain::HotkeyError;

    #[test]
    fn serializes_as_kind_and_detail() {
        let error = AppError::from(HotkeyError::MissingCommandModifier);
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!({ "kind": "InvalidHotkey", "detail": "requires Ctrl, Alt or Win" })
        );
    }
}
