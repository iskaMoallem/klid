#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri injects State into commands by value"
)]

use std::sync::Arc;

use tauri::State;

use crate::domain::{Hotkey, Key, Shortcut, ShortcutId};
use crate::error::AppResult;
use crate::services::{RegistrationFailure, ShortcutDraft, ShortcutService};

type Service<'a> = State<'a, Arc<ShortcutService>>;

#[tauri::command]
pub fn list_shortcuts(service: Service<'_>) -> Vec<Shortcut> {
    service.list()
}

#[tauri::command]
pub fn add_shortcut(service: Service<'_>, draft: ShortcutDraft) -> AppResult<Shortcut> {
    service.add(draft)
}

#[tauri::command]
pub fn update_shortcut(
    service: Service<'_>,
    id: ShortcutId,
    draft: ShortcutDraft,
) -> AppResult<Shortcut> {
    service.update(id, draft)
}

#[tauri::command]
pub fn remove_shortcut(service: Service<'_>, id: ShortcutId) -> AppResult<()> {
    service.remove(id)
}

#[tauri::command]
pub fn set_shortcut_enabled(
    service: Service<'_>,
    id: ShortcutId,
    is_enabled: bool,
) -> AppResult<Shortcut> {
    service.set_enabled(id, is_enabled)
}

#[tauri::command]
pub fn pause_hotkeys(service: Service<'_>) -> AppResult<()> {
    service.pause_all()
}

#[tauri::command]
pub fn resume_hotkeys(service: Service<'_>) -> Vec<RegistrationFailure> {
    service.resume_all()
}

#[tauri::command]
pub fn list_registration_failures(service: Service<'_>) -> Vec<RegistrationFailure> {
    service.registration_failures()
}

#[tauri::command]
pub fn check_hotkey(
    service: Service<'_>,
    hotkey: Hotkey,
    owner: Option<ShortcutId>,
) -> AppResult<()> {
    service.check_hotkey(hotkey, owner)
}

#[tauri::command]
pub fn list_keys() -> Vec<Key> {
    Key::ALL.to_vec()
}
