use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub launch_at_startup: bool,
    pub notify_on_close: bool,
    pub theme: Theme,
    pub onboarding_completed: bool,
}

impl Preferences {
    #[must_use]
    pub const fn starts_with_windows(self) -> bool {
        self.launch_at_startup && self.onboarding_completed
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            launch_at_startup: true,
            notify_on_close: true,
            theme: Theme::System,
            onboarding_completed: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Preferences;

    fn with(launch_at_startup: bool, onboarding_completed: bool) -> Preferences {
        Preferences {
            launch_at_startup,
            onboarding_completed,
            ..Preferences::default()
        }
    }

    #[test]
    fn starts_with_windows_only_after_onboarding_and_when_chosen() {
        assert!(with(true, true).starts_with_windows());
        assert!(!with(true, false).starts_with_windows());
        assert!(!with(false, true).starts_with_windows());
        assert!(!with(false, false).starts_with_windows());
    }
}
