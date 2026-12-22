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
        self.autostart.set_enabled(self.get().launch_at_startup)
    }

    pub fn set(&self, preferences: Preferences) -> AppResult<Preferences> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let current = self.get();
        let is_autostart_changing = current.launch_at_startup != preferences.launch_at_startup;
        if is_autostart_changing {
            self.autostart.set_enabled(preferences.launch_at_startup)?;
        }
        self.settings
            .update(|settings| settings.preferences = preferences)
            .inspect_err(|_| {
                if is_autostart_changing {
                    let _ = self.autostart.set_enabled(current.launch_at_startup);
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

    fn service(store: FakeStore, autostart: &Arc<FakeAutostart>) -> PreferencesService {
        let settings = SharedSettings::new(Arc::new(store), Settings::default());
        PreferencesService::new(Arc::new(settings), autostart.clone())
    }

    fn without_autostart() -> Preferences {
        Preferences {
            launch_at_startup: false,
            ..Preferences::default()
        }
    }

    #[test]
    fn sync_applies_the_saved_choice_to_autostart() {
        let autostart = Arc::new(FakeAutostart::new());

        service(FakeStore::new(), &autostart)
            .sync_autostart()
            .unwrap();

        assert_eq!(autostart.is_enabled(), Some(true));
    }

    #[test]
    fn turning_launch_at_startup_off_disables_autostart_and_saves() {
        let autostart = Arc::new(FakeAutostart::new());
        let preferences = service(FakeStore::new(), &autostart);

        preferences.set(without_autostart()).unwrap();

        assert_eq!(autostart.is_enabled(), Some(false));
        assert_eq!(preferences.get(), without_autostart());
    }

    #[test]
    fn other_changes_leave_autostart_alone() {
        let autostart = Arc::new(FakeAutostart::new());
        let dark = Preferences {
            theme: Theme::Dark,
            ..Preferences::default()
        };

        service(FakeStore::new(), &autostart).set(dark).unwrap();

        assert_eq!(autostart.is_enabled(), None);
    }

    #[test]
    fn a_failed_save_restores_autostart() {
        let autostart = Arc::new(FakeAutostart::new());
        let preferences = service(FakeStore::failing(), &autostart);

        assert!(preferences.set(without_autostart()).is_err());

        assert_eq!(autostart.is_enabled(), Some(true));
        assert_eq!(preferences.get(), Preferences::default());
    }

    #[test]
    fn a_failed_autostart_saves_nothing() {
        let autostart = Arc::new(FakeAutostart::failing());
        let preferences = service(FakeStore::new(), &autostart);

        assert!(preferences.set(without_autostart()).is_err());

        assert_eq!(preferences.get(), Preferences::default());
    }
}
