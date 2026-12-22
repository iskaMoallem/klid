use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::action::Action;
use super::hotkey::Hotkey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(transparent)]
pub struct ShortcutId(Uuid);

impl ShortcutId {
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
}

impl fmt::Display for ShortcutId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    pub id: ShortcutId,
    pub label: String,
    pub hotkey: Hotkey,
    pub action: Action,
    pub is_enabled: bool,
    pub overrides_system: bool,
}

impl Shortcut {
    #[must_use]
    pub fn is_active_override(&self) -> bool {
        self.is_enabled
            && self.overrides_system
            && self.action.is_supported()
            && !self.hotkey.is_reserved_by_system()
    }
}
