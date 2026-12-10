use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{
    Code, Error as PluginError, GlobalShortcutExt, Modifiers as PluginModifiers,
    Shortcut as PluginShortcut,
};

use crate::domain::{Hotkey, Modifier, Modifiers, ShortcutId};
use crate::error::{AppError, AppResult};
use crate::services::ports::HotkeyRegistrar;

type PluginShortcutId = u32;

pub struct GlobalHotkeyRegistrar {
    app: AppHandle,
    bindings: Mutex<HashMap<PluginShortcutId, ShortcutId>>,
}

impl GlobalHotkeyRegistrar {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            bindings: Mutex::new(HashMap::new()),
        }
    }

    pub fn shortcut_id_for(&self, pressed: &PluginShortcut) -> Option<ShortcutId> {
        self.bindings().get(&pressed.id()).copied()
    }

    fn bindings(&self) -> MutexGuard<'_, HashMap<PluginShortcutId, ShortcutId>> {
        self.bindings.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl HotkeyRegistrar for GlobalHotkeyRegistrar {
    fn register(&self, hotkey: Hotkey, shortcut_id: ShortcutId) -> AppResult<()> {
        let plugin_shortcut = to_plugin_shortcut(hotkey)?;
        self.bindings().insert(plugin_shortcut.id(), shortcut_id);
        self.app
            .global_shortcut()
            .register(plugin_shortcut)
            .map_err(|error| {
                self.bindings().remove(&plugin_shortcut.id());
                registration_error(hotkey, &error)
            })
    }

    fn unregister(&self, hotkey: Hotkey) -> AppResult<()> {
        let plugin_shortcut = to_plugin_shortcut(hotkey)?;
        if self.bindings().remove(&plugin_shortcut.id()).is_none() {
            return Ok(());
        }
        self.app
            .global_shortcut()
            .unregister(plugin_shortcut)
            .map_err(|error| AppError::platform(&error))
    }
}

fn to_plugin_shortcut(hotkey: Hotkey) -> AppResult<PluginShortcut> {
    let code = Code::from_str(hotkey.key().code()).map_err(|error| AppError::platform(&error))?;
    Ok(PluginShortcut::new(
        Some(to_plugin_modifiers(hotkey.modifiers())),
        code,
    ))
}

fn to_plugin_modifiers(modifiers: Modifiers) -> PluginModifiers {
    modifiers
        .iter()
        .map(|modifier| match modifier {
            Modifier::Ctrl => PluginModifiers::CONTROL,
            Modifier::Alt => PluginModifiers::ALT,
            Modifier::Shift => PluginModifiers::SHIFT,
            Modifier::Win => PluginModifiers::SUPER,
        })
        .fold(PluginModifiers::empty(), |all, modifier| all | modifier)
}

fn registration_error(hotkey: Hotkey, error: &PluginError) -> AppError {
    match error {
        PluginError::GlobalHotkey(_) => AppError::HotkeyTaken(hotkey.to_string()),
        other => AppError::platform(other),
    }
}

#[cfg(test)]
mod tests {
    use tauri_plugin_global_shortcut::{Code, Modifiers as PluginModifiers};

    use super::to_plugin_shortcut;
    use crate::domain::{Hotkey, Key};

    #[test]
    fn every_key_maps_to_a_plugin_code() {
        for key in Key::ALL {
            let hotkey: Hotkey = format!("Ctrl+{key}").parse().unwrap();
            assert!(
                to_plugin_shortcut(hotkey).is_ok(),
                "{key} has no plugin code"
            );
        }
    }

    #[test]
    fn maps_modifiers_and_key() {
        let hotkey: Hotkey = "Ctrl+Shift+Win+Digit2".parse().unwrap();

        let shortcut = to_plugin_shortcut(hotkey).unwrap();

        assert_eq!(shortcut.key, Code::Digit2);
        assert_eq!(
            shortcut.mods,
            PluginModifiers::CONTROL | PluginModifiers::SHIFT | PluginModifiers::SUPER
        );
    }
}
