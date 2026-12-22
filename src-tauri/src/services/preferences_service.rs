use std::sync::{Arc, Mutex, PoisonError};

use crate::domain::Preferences;
use crate::error::AppResult;
use crate::services::ports::Autostart;
use crate::services::shared_settings::SharedSettings;

pub struct PreferencesService {
    settings: Arc<SharedSettings>,
    autostart: Arc<dyn Autostart>,
    changing: Mutex<()>,
}

impl PreferencesService {
    pub fn new(settings: Arc<SharedSettings>, autostart: Arc<dyn Autostart>) -> Self {
        Self {
            settings,
            autostart,
            changing: Mutex::new(()),
        }
    }

    pub fn get(&self) -> Preferences {
        self.settings.snapshot().preferences
    }

    pub fn sync_autostart(&self) -> AppResult<()> {
        self.autostart.set_enabled(self.get().starts_with_windows())
    }

    pub fn set(&self, preferences: Preferences) -> AppResult<Preferences> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let current = self.get();
        let is_autostart_changing =
            current.starts_with_windows() != preferences.starts_with_windows();
        if is_autostart_changing {
            self.autostart
                .set_enabled(preferences.starts_with_windows())?;
        }
        self.settings
            .update(|settings| settings.preferences = preferences)
            .inspect_err(|_| {
                if is_autostart_changing {
                    let _ = self.autostart.set_enabled(current.starts_with_windows());
                }
            })?;
        Ok(preferences)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::PreferencesService;
    use crate::domain::preferences::Theme;
    use crate::domain::{Preferences, Settings};
    use crate::services::fakes::{FakeAutostart, FakeStore};
    use crate::services::shared_settings::SharedSettings;

    fn onboarded() -> Preferences {
        Preferences {
            onboarding_completed: true,
            ..Preferences::default()
        }
    }

    fn service(
        store: FakeStore,
        autostart: &Arc<FakeAutostart>,
        preferences: Preferences,
    ) -> PreferencesService {
        let settings = Settings {
            preferences,
            ..Settings::default()
        };
        let shared = SharedSettings::new(Arc::new(store), settings);
        PreferencesService::new(Arc::new(shared), autostart.clone())
    }

    fn without_autostart() -> Preferences {
        Preferences {
            launch_at_startup: false,
            ..onboarded()
        }
    }

    #[test]
    fn sync_registers_nothing_before_onboarding() {
        let autostart = Arc::new(FakeAutostart::new());

        service(FakeStore::new(), &autostart, Preferences::default())
            .sync_autostart()
            .unwrap();

        assert_eq!(autostart.is_enabled(), Some(false));
    }

    #[test]
    fn sync_applies_the_saved_choice_after_onboarding() {
        let autostart = Arc::new(FakeAutostart::new());

        service(FakeStore::new(), &autostart, onboarded())
            .sync_autostart()
            .unwrap();

        assert_eq!(autostart.is_enabled(), Some(true));
    }

    #[test]
    fn choosing_launch_at_startup_during_onboarding_registers_nothing() {
        let autostart = Arc::new(FakeAutostart::new());
        let before_onboarding = Preferences {
            launch_at_startup: false,
            ..Preferences::default()
        };
        let preferences = service(FakeStore::new(), &autostart, before_onboarding);

        preferences.set(Preferences::default()).unwrap();

        assert_eq!(autostart.is_enabled(), None);
    }

    #[test]
    fn finishing_onboarding_registers_the_chosen_autostart() {
        let autostart = Arc::new(FakeAutostart::new());
        let preferences = service(FakeStore::new(), &autostart, Preferences::default());

        preferences.set(onboarded()).unwrap();

        assert_eq!(autostart.is_enabled(), Some(true));
    }

    #[test]
    fn turning_launch_at_startup_off_disables_autostart_and_saves() {
        let autostart = Arc::new(FakeAutostart::new());
        let preferences = service(FakeStore::new(), &autostart, onboarded());

        preferences.set(without_autostart()).unwrap();

        assert_eq!(autostart.is_enabled(), Some(false));
        assert_eq!(preferences.get(), without_autostart());
    }

    #[test]
    fn other_changes_leave_autostart_alone() {
        let autostart = Arc::new(FakeAutostart::new());
        let dark = Preferences {
            theme: Theme::Dark,
            ..onboarded()
        };

        service(FakeStore::new(), &autostart, onboarded())
            .set(dark)
            .unwrap();

        assert_eq!(autostart.is_enabled(), None);
    }

    #[test]
    fn a_failed_save_restores_autostart() {
        let autostart = Arc::new(FakeAutostart::new());
        let preferences = service(FakeStore::failing(), &autostart, onboarded());

        assert!(preferences.set(without_autostart()).is_err());

        assert_eq!(autostart.is_enabled(), Some(true));
        assert_eq!(preferences.get(), onboarded());
    }

    #[test]
    fn a_failed_autostart_saves_nothing() {
        let autostart = Arc::new(FakeAutostart::failing());
        let preferences = service(FakeStore::new(), &autostart, onboarded());

        assert!(preferences.set(without_autostart()).is_err());

        assert_eq!(preferences.get(), onboarded());
    }
}
