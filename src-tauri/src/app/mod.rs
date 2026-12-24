mod launch;
mod state;
mod tray;
mod window;

use std::error::Error;
use std::sync::Arc;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Shortcut as PluginShortcut, ShortcutEvent, ShortcutState};
use tauri_specta::Event;

use crate::commands::{self, SystemShortcutRecorded};
use crate::domain::{Interception, InterceptionTarget, Settings, ShortcutId};
use crate::platform::windows::{
    ClipboardTextOutput, ClipboardTextSelection, GlobalHotkeyRegistrar, KeyboardHookInterceptor,
    PluginAutostart, PluginFolderOpener, RegistryTaskbarTheme, WindowsKeyboardLayouts,
};
use crate::services::ports::{LoadedSettings, SettingsStore, TaskbarThemeSource};
use crate::services::{
    ActionDispatcher, ActionPorts, ActionRunner, PreferencesService, SettingsFolder,
    SharedSettings, ShortcutService, StartupReport,
};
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
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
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
            commands.mount_events(app)?;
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
    let arguments: Vec<String> = std::env::args().collect();
    let launch_mode = LaunchMode::detect(&arguments);
    let (settings, report) = split_loaded(loaded, launch_mode);
    app.manage(SettingsFolder::new(
        store.clone(),
        Arc::new(PluginFolderOpener::new(app.clone())),
    ));
    let settings = Arc::new(SharedSettings::new(store, settings));

    let preferences = Arc::new(PreferencesService::new(
        settings.clone(),
        Arc::new(PluginAutostart::new(app.clone())),
    ));
    if let Err(error) = preferences.sync_autostart() {
        eprintln!("launch at startup cannot be applied: {error}");
    }

    let registrar = Arc::new(GlobalHotkeyRegistrar::new(app.clone()));
    let hook_app = app.clone();
    let interceptor = Arc::new(KeyboardHookInterceptor::new(move |interception| {
        handle_interception(&hook_app, interception);
    }));
    let shortcuts = Arc::new(ShortcutService::new(
        settings,
        registrar.clone(),
        interceptor,
    ));
    let runner = Arc::new(ActionRunner::new(
        shortcuts.clone(),
        ActionPorts {
            output: Arc::new(ClipboardTextOutput),
            selection: Arc::new(ClipboardTextSelection),
            layouts: Arc::new(WindowsKeyboardLayouts::default()),
        },
    ));
    let dispatcher = Arc::new(ActionDispatcher::new(move |shortcut_id| {
        if let Err(error) = runner.run(shortcut_id) {
            eprintln!("shortcut {shortcut_id} failed: {error}");
        }
    }));
    shortcuts.register_enabled();
    app.manage(report);
    app.manage(shortcuts);
    app.manage(preferences);
    app.manage(AppState {
        dispatcher,
        registrar,
    });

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

fn split_loaded(loaded: LoadedSettings, launch_mode: LaunchMode) -> (Settings, StartupReport) {
    let report = StartupReport {
        corrupt_settings_backup: loaded
            .corrupt_backup
            .map(|backup| backup.display().to_string()),
        newer_settings_version: loaded.newer_version,
        shows_welcome: launch_mode.shows_welcome(loaded.settings.preferences.onboarding_completed),
    };
    (loaded.settings, report)
}

fn handle_hotkey(app: &AppHandle, pressed: &PluginShortcut, event: ShortcutEvent) {
    if event.state != ShortcutState::Pressed {
        return;
    }
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Some(shortcut_id) = state.registrar.shortcut_id_for(pressed) {
        run_shortcut(app, shortcut_id);
    }
}

fn handle_interception(app: &AppHandle, interception: Interception) {
    match interception.target {
        InterceptionTarget::Shortcut(shortcut_id) => run_shortcut(app, shortcut_id),
        InterceptionTarget::Recorder => {
            let recorded = SystemShortcutRecorded {
                hotkey: interception.hotkey,
            };
            if let Err(error) = recorded.emit(app) {
                eprintln!("recorded hotkey cannot reach the window: {error}");
            }
        }
    }
}

fn run_shortcut(app: &AppHandle, shortcut_id: ShortcutId) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    state.dispatcher.try_submit(shortcut_id);
}
