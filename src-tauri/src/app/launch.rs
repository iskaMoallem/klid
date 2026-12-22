pub const AUTOSTART_ARGUMENT: &str = "--autostart";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    Manual,
    Autostart,
}

impl LaunchMode {
    pub fn detect(arguments: &[String]) -> Self {
        if arguments
            .iter()
            .any(|argument| argument == AUTOSTART_ARGUMENT)
        {
            Self::Autostart
        } else {
            Self::Manual
        }
    }

    pub const fn shows_window(self) -> bool {
        matches!(self, Self::Manual)
    }

    pub const fn shows_welcome(self, onboarding_completed: bool) -> bool {
        self.shows_window() && !onboarding_completed
    }
}

#[cfg(test)]
mod tests {
    use super::{AUTOSTART_ARGUMENT, LaunchMode};

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn autostart_argument_starts_in_tray_only() {
        let mode = LaunchMode::detect(&arguments(&["klid.exe", AUTOSTART_ARGUMENT]));
        assert_eq!(mode, LaunchMode::Autostart);
        assert!(!mode.shows_window());
    }

    #[test]
    fn manual_start_shows_window() {
        let mode = LaunchMode::detect(&arguments(&["klid.exe"]));
        assert_eq!(mode, LaunchMode::Manual);
        assert!(mode.shows_window());
    }

    #[test]
    fn welcome_is_shown_on_a_manual_start_until_onboarding_is_completed() {
        assert!(LaunchMode::Manual.shows_welcome(false));
        assert!(!LaunchMode::Manual.shows_welcome(true));
    }

    #[test]
    fn welcome_is_never_shown_when_started_with_windows() {
        assert!(!LaunchMode::Autostart.shows_welcome(false));
        assert!(!LaunchMode::Autostart.shows_welcome(true));
    }
}
