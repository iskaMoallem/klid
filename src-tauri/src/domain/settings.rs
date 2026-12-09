use serde::{Deserialize, Serialize};

use super::shortcut::Shortcut;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub shortcuts: Vec<Shortcut>,
    pub has_completed_onboarding: bool,
    pub launch_at_login: bool,
}

impl Settings {
    pub const CURRENT_VERSION: u32 = 1;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            shortcuts: Vec::new(),
            has_completed_onboarding: false,
            launch_at_login: false,
        }
    }
}
