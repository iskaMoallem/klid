use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;

macro_rules! define_keys {
    ($($key:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
        pub enum Key {
            $($key),+
        }

        impl Key {
            pub const ALL: &'static [Self] = &[$(Self::$key),+];

            #[must_use]
            pub const fn code(self) -> &'static str {
                match self {
                    $(Self::$key => stringify!($key)),+
                }
            }
        }
    };
}

define_keys!(
    KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP,
    KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1, Digit2, Digit3,
    Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11,
    F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24,
);

impl Key {
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|key| key.code() == code)
    }

    #[must_use]
    pub const fn is_usable_without_command_modifier(self) -> bool {
        matches!(
            self,
            Self::F13
                | Self::F14
                | Self::F15
                | Self::F16
                | Self::F17
                | Self::F18
                | Self::F19
                | Self::F20
                | Self::F21
                | Self::F22
                | Self::F23
                | Self::F24
        )
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn every_key_round_trips_through_its_code() {
        for key in Key::ALL {
            assert_eq!(Key::from_code(key.code()), Some(*key));
        }
    }

    #[test]
    fn serializes_as_its_code() {
        assert_eq!(serde_json::to_string(&Key::Digit2).unwrap(), "\"Digit2\"");
    }

    #[test]
    fn rejects_unknown_code() {
        assert_eq!(Key::from_code("Space"), None);
    }
}
