use serde::Serialize;
use specta::Type;

use super::hotkey::Hotkey;
use super::shortcut::{Shortcut, ShortcutId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SystemShortcutName {
    ClipboardHistory,
    FileExplorer,
    ShowDesktop,
    Run,
    Settings,
    Search,
    QuickLinks,
    QuickSettings,
    NotificationCenter,
    Widgets,
    VoiceTyping,
    Cast,
    Project,
    MinimizeAll,
    GameBar,
    ScreenSnip,
    CopilotKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct SystemShortcut {
    pub hotkey: Hotkey,
    pub name: SystemShortcutName,
}

const KNOWN: [(&str, SystemShortcutName); 17] = [
    ("Win+KeyV", SystemShortcutName::ClipboardHistory),
    ("Win+KeyE", SystemShortcutName::FileExplorer),
    ("Win+KeyD", SystemShortcutName::ShowDesktop),
    ("Win+KeyR", SystemShortcutName::Run),
    ("Win+KeyI", SystemShortcutName::Settings),
    ("Win+KeyS", SystemShortcutName::Search),
    ("Win+KeyX", SystemShortcutName::QuickLinks),
    ("Win+KeyA", SystemShortcutName::QuickSettings),
    ("Win+KeyN", SystemShortcutName::NotificationCenter),
    ("Win+KeyW", SystemShortcutName::Widgets),
    ("Win+KeyH", SystemShortcutName::VoiceTyping),
    ("Win+KeyK", SystemShortcutName::Cast),
    ("Win+KeyP", SystemShortcutName::Project),
    ("Win+KeyM", SystemShortcutName::MinimizeAll),
    ("Win+KeyG", SystemShortcutName::GameBar),
    ("Shift+Win+KeyS", SystemShortcutName::ScreenSnip),
    ("Shift+Win+F23", SystemShortcutName::CopilotKey),
];

#[must_use]
pub fn system_shortcuts() -> Vec<SystemShortcut> {
    KNOWN
        .iter()
        .filter_map(|&(text, name)| {
            text.parse()
                .ok()
                .map(|hotkey| SystemShortcut { hotkey, name })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterceptionTarget {
    Shortcut(ShortcutId),
    Recorder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interception {
    pub hotkey: Hotkey,
    pub target: InterceptionTarget,
}

#[must_use]
pub fn active_overrides(shortcuts: &[Shortcut]) -> Vec<Interception> {
    shortcuts
        .iter()
        .filter(|shortcut| shortcut.is_active_override())
        .map(|shortcut| Interception {
            hotkey: shortcut.hotkey,
            target: InterceptionTarget::Shortcut(shortcut.id),
        })
        .collect()
}

#[must_use]
pub fn recording_interceptions() -> Vec<Interception> {
    system_shortcuts()
        .into_iter()
        .map(|known| Interception {
            hotkey: known.hotkey,
            target: InterceptionTarget::Recorder,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        Interception, InterceptionTarget, KNOWN, active_overrides, recording_interceptions,
        system_shortcuts,
    };
    use crate::domain::{Action, Hotkey, Shortcut, ShortcutId};

    fn shortcut(hotkey: &str, overrides_system: bool, is_enabled: bool) -> Shortcut {
        Shortcut {
            id: ShortcutId::generate(),
            label: "Email".to_owned(),
            hotkey: hotkey.parse().unwrap(),
            action: Action::PasteText {
                text: "me@example.com".to_owned(),
            },
            is_enabled,
            overrides_system,
        }
    }

    #[test]
    fn every_known_windows_shortcut_is_a_valid_hotkey() {
        assert_eq!(system_shortcuts().len(), KNOWN.len());
    }

    #[test]
    fn known_windows_shortcuts_can_be_overridden() {
        assert!(
            system_shortcuts()
                .iter()
                .all(|known| !known.hotkey.is_reserved_by_system())
        );
    }

    #[test]
    fn the_copilot_key_is_win_shift_f23() {
        let copilot: Hotkey = "Win+Shift+F23".parse().unwrap();
        assert!(
            system_shortcuts()
                .iter()
                .any(|known| known.hotkey == copilot)
        );
    }

    #[test]
    fn no_hook_is_needed_without_overrides() {
        let shortcuts = [shortcut("Ctrl+Alt+KeyE", false, true)];
        assert_eq!(active_overrides(&shortcuts), []);
    }

    #[test]
    fn an_enabled_override_needs_the_hook() {
        let normal = shortcut("Ctrl+Alt+KeyE", false, true);
        let overriding = shortcut("Win+KeyV", true, true);

        let overrides = active_overrides(&[normal, overriding.clone()]);

        assert_eq!(
            overrides,
            [Interception {
                hotkey: overriding.hotkey,
                target: InterceptionTarget::Shortcut(overriding.id),
            }]
        );
    }

    #[test]
    fn a_disabled_override_does_not_need_the_hook() {
        let shortcuts = [shortcut("Win+KeyV", true, false)];
        assert_eq!(active_overrides(&shortcuts), []);
    }

    #[test]
    fn an_override_of_a_reserved_hotkey_never_needs_the_hook() {
        let shortcuts = [shortcut("Win+KeyL", true, true)];
        assert_eq!(active_overrides(&shortcuts), []);
    }

    #[test]
    fn recording_intercepts_every_known_windows_shortcut_for_the_recorder() {
        let recording = recording_interceptions();

        assert_eq!(recording.len(), KNOWN.len());
        assert!(
            recording
                .iter()
                .all(|interception| interception.target == InterceptionTarget::Recorder)
        );
    }
}
