mod events;
mod preferences;
mod settings_folder;
mod shortcuts;
mod startup;

use specta_typescript::Typescript;
use tauri::Wry;
use tauri_specta::{Builder, collect_commands, collect_events};

use crate::domain::{Modifier, SystemShortcutName, system_shortcuts};

pub use events::{SystemShortcutRecorded, WindowHidden};

pub const BINDINGS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts");

#[must_use]
pub fn builder() -> Builder<Wry> {
    Builder::<Wry>::new()
        .typ::<Modifier>()
        .typ::<SystemShortcutName>()
        .constant("SYSTEM_SHORTCUTS", system_shortcuts())
        .events(collect_events![WindowHidden, SystemShortcutRecorded])
        .commands(collect_commands![
            shortcuts::list_shortcuts,
            shortcuts::add_shortcut,
            shortcuts::update_shortcut,
            shortcuts::remove_shortcut,
            shortcuts::set_shortcut_enabled,
            shortcuts::pause_hotkeys,
            shortcuts::resume_hotkeys,
            shortcuts::list_registration_failures,
            shortcuts::check_hotkey,
            shortcuts::list_keys,
            startup::startup_report,
            preferences::get_preferences,
            preferences::set_preferences,
            settings_folder::open_settings_folder,
        ])
}

pub fn export_bindings(builder: &Builder<Wry>, path: &str) -> Result<(), specta_typescript::Error> {
    builder.export(Typescript::default(), path)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{BINDINGS_PATH, builder, export_bindings};

    #[test]
    fn committed_bindings_match_the_rust_commands() {
        let directory = tempfile::tempdir().unwrap();
        let fresh_path = directory.path().join("bindings.ts");
        export_bindings(&builder(), fresh_path.to_str().unwrap()).unwrap();

        let fresh = fs::read_to_string(fresh_path).unwrap();
        let committed = fs::read_to_string(BINDINGS_PATH).unwrap_or_default();
        assert!(
            fresh == committed,
            "src/bindings.ts is stale: run `npm run bindings` to regenerate it"
        );
    }

    #[test]
    #[ignore = "writes src/bindings.ts; run through npm run bindings"]
    fn write_bindings() {
        export_bindings(&builder(), BINDINGS_PATH).unwrap();
    }
}
