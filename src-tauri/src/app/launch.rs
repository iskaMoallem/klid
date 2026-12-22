use crate::domain::Settings;

pub const AUTOSTART_ARGUMENT: &str = "--autostart";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    FirstRun,
    Manual,
    Autostart,
}

impl LaunchMode {
    pub fn detect(settings: &Settings, arguments: &[String]) -> Self {
        if !settings.preferences.onboarding_completed {
            Self::FirstRun
        } else if arguments
            .iter()
            .any(|argument| argument == AUTOSTART_ARGUMENT)
        {
            Self::Autostart
        } else {
            Self::Manual
        }
    }

    pub const fn shows_window(self) -> bool {
        !matches!(self, Self::Autostart)
    }
}

#[cfg(test)]
mod tests {
    use super::{AUTOSTART_ARGUMENT, LaunchMode};
    use crate::domain::Settings;

    fn onboarded() -> Settings {
        let mut settings = Settings::default();
        settings.preferences.onboarding_completed = true;
        settings
    }

    fn arguments(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn first_run_wins_over_autostart() {
        let mode = LaunchMode::detect(
            &Settings::default(),
            &arguments(&["klid.exe", AUTOSTART_ARGUMENT]),
        );
        assert_eq!(mode, LaunchMode::FirstRun);
    }

    #[test]
    fn autostart_argument_starts_in_tray_only() {
        let mode = LaunchMode::detect(&onboarded(), &arguments(&["klid.exe", AUTOSTART_ARGUMENT]));
        assert_eq!(mode, LaunchMode::Autostart);
        assert!(!mode.shows_window());
    }

    #[test]
    fn manual_start_shows_window() {
        let mode = LaunchMode::detect(&onboarded(), &arguments(&["klid.exe"]));
        assert_eq!(mode, LaunchMode::Manual);
        assert!(mode.shows_window());
    }
}
