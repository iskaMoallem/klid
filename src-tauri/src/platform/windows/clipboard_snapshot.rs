use std::ops::RangeInclusive;
use std::ptr;
use std::slice;
use std::thread;
use std::time::Duration;

use ::windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use ::windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use ::windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use ::windows::Win32::System::Ole::{
    CF_BITMAP, CF_DSPBITMAP, CF_DSPENHMETAFILE, CF_DSPMETAFILEPICT, CF_ENHMETAFILE, CF_GDIOBJLAST,
    CF_METAFILEPICT, CF_OWNERDISPLAY, CF_PALETTE, CF_PRIVATEFIRST, CLIPBOARD_FORMAT,
};
use ::windows::core::{PCWSTR, w};

use crate::error::{AppError, AppResult};

const OPEN_ATTEMPTS: usize = 10;
const OPEN_RETRY_DELAY: Duration = Duration::from_millis(10);
const HANDLE_FORMATS: [CLIPBOARD_FORMAT; 8] = [
    CF_BITMAP,
    CF_PALETTE,
    CF_METAFILEPICT,
    CF_ENHMETAFILE,
    CF_OWNERDISPLAY,
    CF_DSPBITMAP,
    CF_DSPMETAFILEPICT,
    CF_DSPENHMETAFILE,
];
const PRIVATE_FORMATS: RangeInclusive<u16> = CF_PRIVATEFIRST.0..=CF_GDIOBJLAST.0;
const HISTORY_EXCLUSION_FORMATS: [PCWSTR; 3] = [
    w!("ExcludeClipboardContentFromMonitorProcessing"),
    w!("CanIncludeInClipboardHistory"),
    w!("CanUploadToCloudClipboard"),
];

struct ClipboardEntry {
    format: u32,
    bytes: Vec<u8>,
}

pub struct ClipboardSnapshot {
    entries: Vec<ClipboardEntry>,
}

impl ClipboardSnapshot {
    pub fn capture() -> AppResult<Self> {
        let _open = OpenedClipboard::open()?;
        let entries = formats()
            .filter(|format| is_memory_format(*format))
            .filter_map(read_entry)
            .collect();
        Ok(Self { entries })
    }

    fn restore(&self) -> AppResult<()> {
        let _open = OpenedClipboard::open()?;
        unsafe { EmptyClipboard() }.map_err(|error| AppError::platform(&error))?;
        let failed = self
            .entries
            .iter()
            .map(|entry| write_entry(entry.format, &entry.bytes))
            .filter(Result::is_err)
            .count();
        exclude_from_history()?;
        if failed == 0 {
            Ok(())
        } else {
            Err(AppError::Platform(format!(
                "{failed} clipboard formats could not be restored"
            )))
        }
    }
}

impl Drop for ClipboardSnapshot {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("the clipboard could not be restored: {error}");
        }
    }
}

struct OpenedClipboard;

impl OpenedClipboard {
    fn open() -> AppResult<Self> {
        for _ in 0..OPEN_ATTEMPTS {
            if unsafe { OpenClipboard(None) }.is_ok() {
                return Ok(Self);
            }
            thread::sleep(OPEN_RETRY_DELAY);
        }
        Err(AppError::Platform(
            "the clipboard is in use by another program".to_owned(),
        ))
    }
}

impl Drop for OpenedClipboard {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

pub fn sequence_number() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

fn formats() -> impl Iterator<Item = u32> {
    std::iter::successors(next_format(0), |format| next_format(*format))
}

fn next_format(after: u32) -> Option<u32> {
    let format = unsafe { EnumClipboardFormats(after) };
    (format != 0).then_some(format)
}

fn is_memory_format(format: u32) -> bool {
    u16::try_from(format).is_ok_and(|format| {
        !PRIVATE_FORMATS.contains(&format) && !HANDLE_FORMATS.contains(&CLIPBOARD_FORMAT(format))
    })
}

fn read_entry(format: u32) -> Option<ClipboardEntry> {
    let handle = unsafe { GetClipboardData(format) }.ok()?;
    let memory = HGLOBAL(handle.0);
    let size = unsafe { GlobalSize(memory) };
    let data = unsafe { GlobalLock(memory) };
    if data.is_null() {
        return None;
    }
    let bytes = unsafe { slice::from_raw_parts(data.cast::<u8>(), size) }.to_vec();
    let _ = unsafe { GlobalUnlock(memory) };
    Some(ClipboardEntry { format, bytes })
}

fn write_entry(format: u32, bytes: &[u8]) -> AppResult<()> {
    let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) }
        .map_err(|error| AppError::platform(&error))?;
    let data = unsafe { GlobalLock(memory) };
    if data.is_null() {
        free(memory);
        return Err(AppError::Platform(
            "clipboard memory could not be locked".to_owned(),
        ));
    }
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), data.cast::<u8>(), bytes.len()) };
    let _ = unsafe { GlobalUnlock(memory) };
    if let Err(error) = unsafe { SetClipboardData(format, Some(HANDLE(memory.0))) } {
        free(memory);
        return Err(AppError::platform(&error));
    }
    Ok(())
}

fn free(memory: HGLOBAL) {
    let _ = unsafe { GlobalFree(Some(memory)) };
}

fn exclude_from_history() -> AppResult<()> {
    let excluded = 0_u32.to_ne_bytes();
    for name in HISTORY_EXCLUSION_FORMATS {
        let format = unsafe { RegisterClipboardFormatW(name) };
        if format != 0 {
            write_entry(format, &excluded)?;
        }
    }
    Ok(())
}
