use std::thread;
use std::time::Duration;

use super::{clipboard, keyboard};
use crate::error::AppResult;
use crate::services::ports::TextOutput;

const PASTE_SETTLE_DELAY: Duration = Duration::from_millis(200);

pub struct ClipboardTextOutput;

impl TextOutput for ClipboardTextOutput {
    fn send_text(&self, text: &str) -> AppResult<()> {
        keyboard::wait_for_modifiers_release()?;
        let previous = clipboard::read_text();
        clipboard::write_text(text)?;
        let pasted = keyboard::send_paste();
        thread::sleep(PASTE_SETTLE_DELAY);
        if let Some(previous) = previous {
            clipboard::write_text(&previous)?;
        }
        pasted
    }
}
