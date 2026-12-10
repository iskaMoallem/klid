use crate::domain::layout::{KeyboardLayout, LanguageId};
use crate::error::{AppError, AppResult};
use crate::services::ports::{KeyboardLayouts, TextSelection};

pub struct PendingLayoutFixer;

fn not_available<T>() -> AppResult<T> {
    Err(AppError::Platform(
        "fixing the keyboard layout is not available yet".to_owned(),
    ))
}

impl TextSelection for PendingLayoutFixer {
    fn read(&self) -> AppResult<Option<String>> {
        not_available()
    }

    fn replace(&self, _text: &str) -> AppResult<()> {
        not_available()
    }
}

impl KeyboardLayouts for PendingLayoutFixer {
    fn conversion_pair(&self) -> AppResult<(KeyboardLayout, KeyboardLayout)> {
        not_available()
    }

    fn activate(&self, _language: LanguageId) -> AppResult<()> {
        not_available()
    }
}
