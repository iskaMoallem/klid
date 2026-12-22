use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use specta::Type;

use super::key::Key;
use super::modifiers::{Modifier, Modifiers};

const SEPARATOR: char = '+';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(try_from = "String", into = "String")]
#[specta(type = String)]
pub struct Hotkey {
    modifiers: Modifiers,
    key: Key,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyError {
    MissingKey,
    UnknownKey(String),
    UnknownModifier(String),
    DuplicateModifier(Modifier),
    MissingCommandModifier,
}

impl Hotkey {
    pub fn new(modifiers: Modifiers, key: Key) -> Result<Self, HotkeyError> {
        if modifiers.has_command_modifier() || key.is_usable_without_command_modifier() {
            Ok(Self { modifiers, key })
        } else {
            Err(HotkeyError::MissingCommandModifier)
        }
    }

    #[must_use]
    pub const fn modifiers(self) -> Modifiers {
        self.modifiers
    }

    #[must_use]
    pub const fn key(self) -> Key {
        self.key
    }

    #[must_use]
    pub fn is_reserved_by_system(self) -> bool {
        let only_ctrl = Modifiers::default().with(Modifier::Ctrl);
        let only_alt = Modifiers::default().with(Modifier::Alt);
        let only_win = Modifiers::default().with(Modifier::Win);
        (self.modifiers == only_ctrl && CTRL_EDITING_KEYS.contains(&self.key))
            || (self.modifiers == only_alt && self.key == Key::F4)
            || (self.modifiers == only_win && self.key == Key::KeyL)
    }
}

const CTRL_EDITING_KEYS: [Key; 13] = [
    Key::KeyA,
    Key::KeyC,
    Key::KeyF,
    Key::KeyN,
    Key::KeyO,
    Key::KeyP,
    Key::KeyS,
    Key::KeyT,
    Key::KeyV,
    Key::KeyW,
    Key::KeyX,
    Key::KeyY,
    Key::KeyZ,
];

impl FromStr for Hotkey {
    type Err = HotkeyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts: Vec<&str> = text.split(SEPARATOR).map(str::trim).collect();
        let key_code = parts
            .pop()
            .filter(|code| !code.is_empty())
            .ok_or(HotkeyError::MissingKey)?;
        let key =
            Key::from_code(key_code).ok_or_else(|| HotkeyError::UnknownKey(key_code.to_owned()))?;
        Self::new(parse_modifiers(&parts)?, key)
    }
}

fn parse_modifiers(names: &[&str]) -> Result<Modifiers, HotkeyError> {
    names
        .iter()
        .try_fold(Modifiers::default(), |modifiers, name| {
            let modifier = Modifier::from_name(name)
                .ok_or_else(|| HotkeyError::UnknownModifier((*name).to_owned()))?;
            if modifiers.contains(modifier) {
                Err(HotkeyError::DuplicateModifier(modifier))
            } else {
                Ok(modifiers.with(modifier))
            }
        })
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for modifier in self.modifiers.iter() {
            write!(formatter, "{}{SEPARATOR}", modifier.name())?;
        }
        formatter.write_str(self.key.code())
    }
}

impl TryFrom<String> for Hotkey {
    type Error = HotkeyError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Hotkey> for String {
    fn from(hotkey: Hotkey) -> Self {
        hotkey.to_string()
    }
}

impl fmt::Display for HotkeyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey => formatter.write_str("missing key"),
            Self::UnknownKey(code) => write!(formatter, "unknown key `{code}`"),
            Self::UnknownModifier(name) => write!(formatter, "unknown modifier `{name}`"),
            Self::DuplicateModifier(modifier) => {
                write!(formatter, "duplicate modifier `{}`", modifier.name())
            }
            Self::MissingCommandModifier => formatter.write_str("requires Ctrl, Alt or Win"),
        }
    }
}

impl std::error::Error for HotkeyError {}

#[cfg(test)]
mod tests {
    use super::{Hotkey, HotkeyError, Key, Modifier};

    #[test]
    fn parses_and_displays_ctrl_shift_digit2() {
        let hotkey: Hotkey = "Ctrl+Shift+Digit2".parse().unwrap();

        assert_eq!(hotkey.key(), Key::Digit2);
        assert!(hotkey.modifiers().contains(Modifier::Ctrl));
        assert!(hotkey.modifiers().contains(Modifier::Shift));
        assert_eq!(hotkey.to_string(), "Ctrl+Shift+Digit2");
    }

    #[test]
    fn displays_modifiers_in_canonical_order() {
        let hotkey: Hotkey = "Shift+Ctrl+KeyA".parse().unwrap();
        assert_eq!(hotkey.to_string(), "Ctrl+Shift+KeyA");
    }

    #[test]
    fn rejects_hotkey_without_ctrl_alt_or_win() {
        assert_eq!(
            "Shift+KeyA".parse::<Hotkey>(),
            Err(HotkeyError::MissingCommandModifier)
        );
        assert_eq!(
            "KeyA".parse::<Hotkey>(),
            Err(HotkeyError::MissingCommandModifier)
        );
    }

    #[test]
    fn accepts_f13_to_f24_alone() {
        assert!("F13".parse::<Hotkey>().is_ok());
        assert!("F24".parse::<Hotkey>().is_ok());
        assert!("F12".parse::<Hotkey>().is_err());
    }

    #[test]
    fn rejects_malformed_text() {
        assert_eq!("".parse::<Hotkey>(), Err(HotkeyError::MissingKey));
        assert_eq!("Ctrl+".parse::<Hotkey>(), Err(HotkeyError::MissingKey));
        assert_eq!(
            "Ctrl+Space".parse::<Hotkey>(),
            Err(HotkeyError::UnknownKey("Space".to_owned()))
        );
        assert_eq!(
            "Hyper+KeyA".parse::<Hotkey>(),
            Err(HotkeyError::UnknownModifier("Hyper".to_owned()))
        );
        assert_eq!(
            "Ctrl+Ctrl+KeyA".parse::<Hotkey>(),
            Err(HotkeyError::DuplicateModifier(Modifier::Ctrl))
        );
    }

    #[test]
    fn editing_and_window_shortcuts_are_reserved() {
        for text in ["Ctrl+KeyC", "Ctrl+KeyV", "Ctrl+KeyZ", "Alt+F4", "Win+KeyL"] {
            assert!(
                text.parse::<Hotkey>().unwrap().is_reserved_by_system(),
                "{text}"
            );
        }
    }

    #[test]
    fn extra_modifiers_are_not_reserved() {
        for text in [
            "Ctrl+Shift+KeyC",
            "Ctrl+Alt+KeyV",
            "Ctrl+Digit2",
            "Ctrl+Alt+F4",
        ] {
            assert!(
                !text.parse::<Hotkey>().unwrap().is_reserved_by_system(),
                "{text}"
            );
        }
    }

    #[test]
    fn serializes_as_text() {
        let hotkey: Hotkey = "Ctrl+Alt+F5".parse().unwrap();
        let json = serde_json::to_string(&hotkey).unwrap();

        assert_eq!(json, "\"Ctrl+Alt+F5\"");
        assert_eq!(serde_json::from_str::<Hotkey>(&json).unwrap(), hotkey);
        assert!(serde_json::from_str::<Hotkey>("\"KeyA\"").is_err());
    }
}
