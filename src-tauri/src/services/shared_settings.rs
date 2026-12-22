use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::domain::Settings;
use crate::error::AppResult;
use crate::services::ports::SettingsStore;

pub struct SharedSettings {
    store: Arc<dyn SettingsStore>,
    current: Mutex<Settings>,
}

impl SharedSettings {
    pub fn new(store: Arc<dyn SettingsStore>, settings: Settings) -> Self {
        Self {
            store,
            current: Mutex::new(settings),
        }
    }

    pub fn snapshot(&self) -> Settings {
        self.lock().clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> AppResult<()> {
        let mut current = self.lock();
        let mut next = current.clone();
        change(&mut next);
        self.store.save(&next)?;
        *current = next;
        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::SharedSettings;
    use crate::domain::Settings;
    use crate::domain::preferences::Theme;
    use crate::services::fakes::FakeStore;

    #[test]
    fn update_saves_and_keeps_the_change() {
        let store = Arc::new(FakeStore::new());
        let settings = SharedSettings::new(store.clone(), Settings::default());

        settings
            .update(|settings| settings.preferences.theme = Theme::Dark)
            .unwrap();

        assert_eq!(settings.snapshot().preferences.theme, Theme::Dark);
        assert_eq!(store.saved(), Some(settings.snapshot()));
    }

    #[test]
    fn a_failed_save_keeps_the_previous_settings() {
        let settings = SharedSettings::new(Arc::new(FakeStore::failing()), Settings::default());

        let result = settings.update(|settings| settings.preferences.theme = Theme::Dark);

        assert!(result.is_err());
        assert_eq!(settings.snapshot(), Settings::default());
    }
}
