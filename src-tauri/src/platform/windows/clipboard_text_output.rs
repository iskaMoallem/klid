use super::clipboard;
use crate::error::AppResult;
use crate::services::ports::TextOutput;

pub struct ClipboardTextOutput;

impl TextOutput for ClipboardTextOutput {
    fn send_text(&self, text: &str) -> AppResult<()> {
        clipboard::paste(text)
    }
}
