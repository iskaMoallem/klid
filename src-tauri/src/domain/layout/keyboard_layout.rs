use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LanguageId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub scan_code: u16,
    pub is_shifted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardLayout {
    language: LanguageId,
    characters: HashMap<KeyStroke, char>,
    strokes: HashMap<char, KeyStroke>,
}

impl KeyboardLayout {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "platform reads the Windows layouts in stage 2b")
    )]
    pub fn new(language: LanguageId, keys: impl IntoIterator<Item = (KeyStroke, char)>) -> Self {
        let mut keys: Vec<(KeyStroke, char)> = keys
            .into_iter()
            .filter(|(_, character)| !character.is_control())
            .collect();
        keys.sort_unstable_by_key(|(stroke, _)| (stroke.is_shifted, stroke.scan_code));

        let mut strokes = HashMap::new();
        for (stroke, character) in &keys {
            strokes.entry(*character).or_insert(*stroke);
        }
        Self {
            language,
            characters: keys.into_iter().collect(),
            strokes,
        }
    }

    #[must_use]
    pub const fn language(&self) -> LanguageId {
        self.language
    }

    #[must_use]
    pub fn character(&self, stroke: KeyStroke) -> Option<char> {
        self.characters.get(&stroke).copied()
    }

    #[must_use]
    pub fn stroke(&self, character: char) -> Option<KeyStroke> {
        self.strokes.get(&character).copied()
    }

    #[must_use]
    pub fn contains(&self, character: char) -> bool {
        self.strokes.contains_key(&character)
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyStroke, KeyboardLayout, LanguageId};

    fn stroke(scan_code: u16, is_shifted: bool) -> KeyStroke {
        KeyStroke {
            scan_code,
            is_shifted,
        }
    }

    #[test]
    fn prefers_the_unshifted_stroke_for_a_character_on_two_keys() {
        let layout = KeyboardLayout::new(
            LanguageId(1),
            [(stroke(5, true), 'x'), (stroke(9, false), 'x')],
        );
        assert_eq!(layout.stroke('x'), Some(stroke(9, false)));
    }

    #[test]
    fn ignores_control_characters() {
        let layout = KeyboardLayout::new(LanguageId(1), [(stroke(28, false), '\r')]);
        assert!(!layout.contains('\r'));
        assert_eq!(layout.character(stroke(28, false)), None);
    }
}
