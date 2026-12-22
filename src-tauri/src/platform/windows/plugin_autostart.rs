use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use crate::error::{AppError, AppResult};
use crate::services::ports::Autostart;

pub struct PluginAutostart {
    app: AppHandle,
}

impl PluginAutostart {
    pub const fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl Autostart for PluginAutostart {
    fn set_enabled(&self, is_enabled: bool) -> AppResult<()> {
        if cfg!(debug_assertions) {
            return Ok(());
        }
        let launcher = self.app.autolaunch();
        let result = if is_enabled {
            launcher.enable()
        } else {
            launcher.disable()
        };
        result.map_err(|error| AppError::platform(&error))
    }
}
