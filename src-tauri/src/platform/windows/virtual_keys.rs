use crate::domain::Key;

const FIRST_LETTER: u32 = 0x41;
const LAST_LETTER: u32 = 0x5A;
const FIRST_DIGIT: u32 = 0x30;
const LAST_DIGIT: u32 = 0x39;
const FIRST_FUNCTION_KEY: u32 = 0x70;
const LAST_FUNCTION_KEY: u32 = 0x87;

const LETTER_COUNT: u32 = LAST_LETTER - FIRST_LETTER + 1;
const DIGIT_COUNT: u32 = LAST_DIGIT - FIRST_DIGIT + 1;

pub fn key_from_virtual_key(virtual_key: u32) -> Option<Key> {
    let index = match virtual_key {
        FIRST_LETTER..=LAST_LETTER => virtual_key - FIRST_LETTER,
        FIRST_DIGIT..=LAST_DIGIT => LETTER_COUNT + virtual_key - FIRST_DIGIT,
        FIRST_FUNCTION_KEY..=LAST_FUNCTION_KEY => {
            LETTER_COUNT + DIGIT_COUNT + virtual_key - FIRST_FUNCTION_KEY
        }
        _ => return None,
    };
    Key::ALL.get(usize::try_from(index).ok()?).copied()
}

#[cfg(test)]
mod tests {
    use super::key_from_virtual_key;
    use crate::domain::Key;

    #[test]
    fn letters_map_to_their_keys() {
        for (offset, letter) in ('A'..='Z').enumerate() {
            let virtual_key = 0x41 + u32::try_from(offset).unwrap();
            assert_eq!(
                key_from_virtual_key(virtual_key).map(Key::code),
                Some(format!("Key{letter}").as_str())
            );
        }
    }

    #[test]
    fn digits_map_to_their_keys() {
        for digit in 0..=9 {
            assert_eq!(
                key_from_virtual_key(0x30 + digit).map(Key::code),
                Some(format!("Digit{digit}").as_str())
            );
        }
    }

    #[test]
    fn function_keys_map_to_their_keys() {
        for number in 1..=24 {
            assert_eq!(
                key_from_virtual_key(0x6F + number).map(Key::code),
                Some(format!("F{number}").as_str())
            );
        }
    }

    #[test]
    fn other_keys_are_ignored() {
        for virtual_key in [0x0D, 0x10, 0x20, 0x5B, 0xE8] {
            assert_eq!(key_from_virtual_key(virtual_key), None);
        }
    }
}
