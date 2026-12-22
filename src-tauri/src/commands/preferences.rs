#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri injects State into commands by value"
)]

use std::sync::Arc;

use tauri::State;

use crate::domain::Preferences;
use crate::error::AppResult;
use crate::services::PreferencesService;

type Service<'a> = State<'a, Arc<PreferencesService>>;

#[tauri::command]
pub fn get_preferences(service: Service<'_>) -> Preferences {
    service.get()
}

#[tauri::command]
pub fn set_preferences(service: Service<'_>, preferences: Preferences) -> AppResult<Preferences> {
    service.set(preferences)
}
