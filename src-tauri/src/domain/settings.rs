use serde::{Deserialize, Serialize};

use super::preferences::Preferences;
use super::shortcut::Shortcut;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub shortcuts: Vec<Shortcut>,
    pub preferences: Preferences,
}

impl Settings {
    pub const CURRENT_VERSION: u32 = 3;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            shortcuts: Vec::new(),
            preferences: Preferences::default(),
        }
    }
}
