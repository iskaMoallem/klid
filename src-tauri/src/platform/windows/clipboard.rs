use arboard::{Clipboard, SetExtWindows};

use crate::error::{AppError, AppResult};

pub fn read_text() -> Option<String> {
    Clipboard::new().ok()?.get_text().ok()
}

pub fn write_text(text: &str) -> AppResult<()> {
    Clipboard::new()
        .and_then(|mut clipboard| clipboard.set().exclude_from_history().text(text))
        .map_err(|error| AppError::platform(&error))
}
