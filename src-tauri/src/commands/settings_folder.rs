#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri injects State into commands by value"
)]

use tauri::State;

use crate::error::AppResult;
use crate::services::SettingsFolder;

#[tauri::command]
pub fn open_settings_folder(folder: State<'_, SettingsFolder>) -> AppResult<()> {
    folder.open()
}
