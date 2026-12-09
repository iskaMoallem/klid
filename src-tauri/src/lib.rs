//! Klid core: everything that runs natively (hotkeys, clipboard, vault) lives here.

/// Builds and runs the Tauri application. Called from `main.rs`.
///
/// # Panics
///
/// Panics if the Tauri runtime fails to start (for example, if `WebView2` is missing).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
