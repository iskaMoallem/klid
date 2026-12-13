mod launch;
mod state;
mod tray;
mod window;

use std::error::Error;
use std::sync::Arc;
use std::thread;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Shortcut as PluginShortcut, ShortcutEvent, ShortcutState};

use crate::commands;
use crate::platform::windows::{
    ClipboardTextOutput, ClipboardTextSelection, GlobalHotkeyRegistrar, RegistryTaskbarTheme,
    WindowsKeyboardLayouts,
};
use crate::services::ports::{SettingsStore, TaskbarThemeSource};
use crate::services::{ActionPorts, ActionRunner, ShortcutService, StartupReport};
use crate::storage::JsonSettingsStore;
use launch::{AUTOSTART_ARGUMENT, LaunchMode};
use state::AppState;

pub fn run() -> tauri::Result<()> {
    let commands = commands::builder();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show_main_window(app);
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([AUTOSTART_ARGUMENT])
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(handle_hotkey)
                .build(),
        )
        .invoke_handler(commands.invoke_handler())
        .setup(move |app| {
            if cfg!(debug_assertions) {
                commands::export_bindings(&commands, commands::BINDINGS_PATH)?;
            }
            start(app.handle())
        })
        .on_window_event(window::hide_instead_of_closing)
        .run(tauri::generate_context!())
}

fn start(app: &AppHandle) -> Result<(), Box<dyn Error>> {
    let store = Arc::new(JsonSettingsStore::in_directory(
        app.path().app_config_dir()?,
    ));
    let loaded = store.load()?;
    let corrupt_settings_backup = loaded
        .corrupt_backup
        .map(|backup| backup.display().to_string());
    let arguments: Vec<String> = std::env::args().collect();
    let launch_mode = LaunchMode::detect(&loaded.settings, &arguments);

    let registrar = Arc::new(GlobalHotkeyRegistrar::new(app.clone()));
    let shortcuts = Arc::new(ShortcutService::new(
        store,
        registrar.clone(),
        loaded.settings,
    ));
    let runner = Arc::new(ActionRunner::new(
        shortcuts.clone(),
        ActionPorts {
            output: Arc::new(ClipboardTextOutput),
            selection: Arc::new(ClipboardTextSelection),
            layouts: Arc::new(WindowsKeyboardLayouts::default()),
        },
    ));
    shortcuts.register_enabled();
    app.manage(StartupReport {
        corrupt_settings_backup,
    });
    app.manage(shortcuts);
    app.manage(AppState { runner, registrar });

    let taskbar = RegistryTaskbarTheme;
    tray::create_tray(app, taskbar.current())?;
    let handle = app.clone();
    if let Err(error) = taskbar.watch(Box::new(move |theme| {
        tray::follow_taskbar_theme(&handle, theme);
    })) {
        eprintln!("the taskbar theme cannot be followed: {error}");
    }
    if launch_mode.shows_window() {
        window::show_main_window(app);
    }
    Ok(())
}

fn handle_hotkey(app: &AppHandle, pressed: &PluginShortcut, event: ShortcutEvent) {
    if event.state != ShortcutState::Pressed {
        return;
    }
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(shortcut_id) = state.registrar.shortcut_id_for(pressed) else {
        return;
    };
    let runner = state.runner.clone();
    thread::spawn(move || {
        if let Err(error) = runner.run(shortcut_id) {
            eprintln!("shortcut {shortcut_id} failed: {error}");
        }
    });
}
