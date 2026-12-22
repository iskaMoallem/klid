use std::sync::Arc;

use crate::error::AppResult;
use crate::services::ports::{FolderOpener, SettingsStore};

pub struct SettingsFolder {
    store: Arc<dyn SettingsStore>,
    opener: Arc<dyn FolderOpener>,
}

impl SettingsFolder {
    pub fn new(store: Arc<dyn SettingsStore>, opener: Arc<dyn FolderOpener>) -> Self {
        Self { store, opener }
    }

    pub fn open(&self) -> AppResult<()> {
        self.opener.open(&self.store.folder()?)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use super::SettingsFolder;
    use crate::error::AppError;
    use crate::services::fakes::{FAKE_SETTINGS_FOLDER, FakeFolderOpener, FakeStore};

    #[test]
    fn opens_the_folder_the_store_uses() {
        let opener = Arc::new(FakeFolderOpener::new());
        let folder = SettingsFolder::new(Arc::new(FakeStore::new()), opener.clone());

        folder.open().unwrap();

        assert_eq!(opener.opened(), [PathBuf::from(FAKE_SETTINGS_FOLDER)]);
    }

    #[test]
    fn opens_nothing_when_the_folder_is_unavailable() {
        let opener = Arc::new(FakeFolderOpener::new());
        let folder = SettingsFolder::new(Arc::new(FakeStore::failing()), opener.clone());

        assert!(matches!(folder.open(), Err(AppError::Storage(_))));
        assert_eq!(opener.opened(), Vec::<PathBuf>::new());
    }
}
