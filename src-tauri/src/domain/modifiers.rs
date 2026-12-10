use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Type)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Win,
}

impl Modifier {
    pub const ALL: [Self; 4] = [Self::Ctrl, Self::Alt, Self::Shift, Self::Win];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
            Self::Shift => "Shift",
            Self::Win => "Win",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|modifier| modifier.name() == name)
    }

    const fn bit(self) -> u8 {
        match self {
            Self::Ctrl => 0b0001,
            Self::Alt => 0b0010,
            Self::Shift => 0b0100,
            Self::Win => 0b1000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Modifiers {
    bits: u8,
}

impl Modifiers {
    #[must_use]
    pub const fn with(self, modifier: Modifier) -> Self {
        Self {
            bits: self.bits | modifier.bit(),
        }
    }

    #[must_use]
    pub const fn contains(self, modifier: Modifier) -> bool {
        self.bits & modifier.bit() != 0
    }

    #[must_use]
    pub const fn has_command_modifier(self) -> bool {
        self.contains(Modifier::Ctrl)
            || self.contains(Modifier::Alt)
            || self.contains(Modifier::Win)
    }

    pub fn iter(self) -> impl Iterator<Item = Modifier> {
        Modifier::ALL
            .into_iter()
            .filter(move |modifier| self.contains(*modifier))
    }
}

impl FromIterator<Modifier> for Modifiers {
    fn from_iter<I: IntoIterator<Item = Modifier>>(modifiers: I) -> Self {
        modifiers.into_iter().fold(Self::default(), Self::with)
    }
}

#[cfg(test)]
mod tests {
    use super::{Modifier, Modifiers};

    #[test]
    fn iterates_in_canonical_order() {
        let modifiers: Modifiers = [Modifier::Shift, Modifier::Ctrl].into_iter().collect();
        assert_eq!(
            modifiers.iter().collect::<Vec<_>>(),
            [Modifier::Ctrl, Modifier::Shift]
        );
    }

    #[test]
    fn shift_alone_is_not_a_command_modifier() {
        assert!(
            !Modifiers::default()
                .with(Modifier::Shift)
                .has_command_modifier()
        );
    }
}
