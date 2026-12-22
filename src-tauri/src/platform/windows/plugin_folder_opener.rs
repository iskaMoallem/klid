use std::path::Path;

use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::error::{AppError, AppResult};
use crate::services::ports::FolderOpener;

pub struct PluginFolderOpener {
    app: AppHandle,
}

impl PluginFolderOpener {
    pub const fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl FolderOpener for PluginFolderOpener {
    fn open(&self, folder: &Path) -> AppResult<()> {
        self.app
            .opener()
            .open_path(folder.to_string_lossy(), None::<&str>)
            .map_err(|error| AppError::platform(&error))
    }
}
