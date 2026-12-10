use super::{KeyStroke, KeyboardLayout, LanguageId};

pub const ENGLISH: LanguageId = LanguageId(0x0409);
pub const HEBREW: LanguageId = LanguageId(0x040D);

type KeyRow = (u16, char, char);

const PLAIN_KEYS: [KeyRow; 8] = [
    (30, 'a', 'ש'),
    (37, 'k', 'ל'),
    (22, 'u', 'ו'),
    (24, 'o', 'ם'),
    (51, ',', 'ת'),
    (2, '1', '1'),
    (57, ' ', ' '),
    (28, '\r', '\r'),
];

const SHIFTED_KEYS: [KeyRow; 2] = [(30, 'A', 'A'), (51, '<', '>')];

pub fn english() -> KeyboardLayout {
    layout(ENGLISH, |english, _| english)
}

pub fn hebrew() -> KeyboardLayout {
    layout(HEBREW, |_, hebrew| hebrew)
}

fn layout(language: LanguageId, pick: fn(char, char) -> char) -> KeyboardLayout {
    let keys = rows(&PLAIN_KEYS, false)
        .chain(rows(&SHIFTED_KEYS, true))
        .map(|(stroke, english, hebrew)| (stroke, pick(english, hebrew)));
    KeyboardLayout::new(language, keys)
}

fn rows(table: &[KeyRow], is_shifted: bool) -> impl Iterator<Item = (KeyStroke, char, char)> {
    table.iter().map(move |&(scan_code, english, hebrew)| {
        let stroke = KeyStroke {
            scan_code,
            is_shifted,
        };
        (stroke, english, hebrew)
    })
}
