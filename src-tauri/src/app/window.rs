use tauri::{AppHandle, Manager, Window, WindowEvent};
use tauri_specta::Event;

use crate::commands::WindowHidden;

const MAIN_WINDOW_LABEL: &str = "main";

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn hide_instead_of_closing(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        if window.hide().is_ok() {
            let _ = WindowHidden.emit(window);
        }
    }
}
