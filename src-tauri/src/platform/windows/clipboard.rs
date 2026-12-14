use std::thread;
use std::time::{Duration, Instant};

use ::windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use arboard::{Clipboard, SetExtWindows};

use super::keyboard;
use crate::error::{AppError, AppResult};

const COPY_TIMEOUT: Duration = Duration::from_millis(500);
const PASTE_SETTLE_DELAY: Duration = Duration::from_millis(200);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

struct ClipboardSnapshot {
    text: Option<String>,
}

impl ClipboardSnapshot {
    fn capture() -> Self {
        Self { text: read_text() }
    }
}

impl Drop for ClipboardSnapshot {
    fn drop(&mut self) {
        if let Some(text) = &self.text
            && let Err(error) = write_text(text)
        {
            eprintln!("the clipboard could not be restored: {error}");
        }
    }
}

pub fn paste(text: &str) -> AppResult<()> {
    keyboard::wait_for_modifiers_release()?;
    let _snapshot = ClipboardSnapshot::capture();
    write_text(text)?;
    keyboard::send_paste()?;
    thread::sleep(PASTE_SETTLE_DELAY);
    Ok(())
}

pub fn copy_selection() -> AppResult<Option<String>> {
    keyboard::wait_for_modifiers_release()?;
    let _snapshot = ClipboardSnapshot::capture();
    let before = sequence_number();
    keyboard::send_copy()?;
    if !wait_for_change(before) {
        return Ok(None);
    }
    Ok(read_text().filter(|text| !text.is_empty()))
}

fn wait_for_change(before: u32) -> bool {
    let deadline = Instant::now() + COPY_TIMEOUT;
    while sequence_number() == before {
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(POLL_INTERVAL);
    }
    true
}

fn read_text() -> Option<String> {
    Clipboard::new().ok()?.get_text().ok()
}

fn write_text(text: &str) -> AppResult<()> {
    Clipboard::new()
        .and_then(|mut clipboard| clipboard.set().exclude_from_history().text(text))
        .map_err(|error| AppError::platform(&error))
}

fn sequence_number() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}
