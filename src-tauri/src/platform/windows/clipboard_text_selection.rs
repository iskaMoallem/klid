use super::clipboard;
use crate::error::AppResult;
use crate::services::ports::TextSelection;

pub struct ClipboardTextSelection;

impl TextSelection for ClipboardTextSelection {
    fn read(&self) -> AppResult<Option<String>> {
        clipboard::copy_selection()
    }

    fn replace(&self, text: &str) -> AppResult<()> {
        clipboard::paste(text)
    }
}
