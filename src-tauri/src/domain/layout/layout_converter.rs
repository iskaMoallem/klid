use std::cmp::Ordering;

use super::keyboard_layout::{KeyboardLayout, LanguageId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    pub text: String,
    pub target: LanguageId,
}

#[derive(Debug, Clone)]
pub struct LayoutConverter {
    first: KeyboardLayout,
    second: KeyboardLayout,
}

impl LayoutConverter {
    #[must_use]
    pub const fn new(first: KeyboardLayout, second: KeyboardLayout) -> Self {
        Self { first, second }
    }

    #[must_use]
    pub fn convert(&self, text: &str) -> Option<Conversion> {
        let (source, target) = self.detect_source(text)?;
        Some(Conversion {
            text: text
                .chars()
                .map(|character| translate(character, source, target))
                .collect(),
            target: target.language(),
        })
    }

    fn detect_source(&self, text: &str) -> Option<(&KeyboardLayout, &KeyboardLayout)> {
        let first_votes = count_distinctive(text, &self.first, &self.second);
        let second_votes = count_distinctive(text, &self.second, &self.first);
        match first_votes.cmp(&second_votes) {
            Ordering::Greater => Some((&self.first, &self.second)),
            Ordering::Less => Some((&self.second, &self.first)),
            Ordering::Equal => None,
        }
    }
}

fn count_distinctive(text: &str, layout: &KeyboardLayout, other: &KeyboardLayout) -> usize {
    text.chars()
        .filter(|character| layout.contains(*character) && !other.contains(*character))
        .count()
}

fn translate(character: char, source: &KeyboardLayout, target: &KeyboardLayout) -> char {
    source
        .stroke(character)
        .and_then(|stroke| target.character(stroke))
        .unwrap_or(character)
}

#[cfg(test)]
mod tests {
    use super::{Conversion, LayoutConverter};
    use crate::domain::layout::test_layouts::{ENGLISH, HEBREW, english, hebrew};

    fn convert(text: &str) -> Option<Conversion> {
        LayoutConverter::new(english(), hebrew()).convert(text)
    }

    #[test]
    fn converts_english_typed_by_mistake_to_hebrew() {
        assert_eq!(
            convert("akuo"),
            Some(Conversion {
                text: "שלום".to_owned(),
                target: HEBREW,
            })
        );
    }

    #[test]
    fn converts_hebrew_typed_by_mistake_to_english() {
        assert_eq!(
            convert("שלום"),
            Some(Conversion {
                text: "akuo".to_owned(),
                target: ENGLISH,
            })
        );
    }

    #[test]
    fn keeps_the_shift_state_of_each_key() {
        assert_eq!(convert("a<").unwrap().text, "ש>");
    }

    #[test]
    fn keeps_spaces_digits_and_unknown_characters() {
        assert_eq!(convert("akuo 1 @!").unwrap().text, "שלום 1 @!");
    }

    #[test]
    fn detects_the_source_layout_by_majority() {
        let conversion = convert("akuo ש").unwrap();
        assert_eq!(conversion.text, "שלום ש");
        assert_eq!(conversion.target, HEBREW);
    }

    #[test]
    fn leaves_text_without_a_majority_unchanged() {
        assert_eq!(convert(""), None);
        assert_eq!(convert("1 A"), None);
        assert_eq!(convert("aש"), None);
    }
}
