use std::ops::RangeInclusive;
use std::sync::Mutex;

use ::windows::Win32::Foundation::{LPARAM, WPARAM};
use ::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, HKL, MAPVK_VSC_TO_VK, MapVirtualKeyExW, ToUnicodeEx, VK_LSHIFT, VK_SHIFT,
};
use ::windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
};

use crate::domain::layout::{KeyStroke, KeyboardLayout, LanguageId};
use crate::error::{AppError, AppResult};
use crate::services::ports::KeyboardLayouts;

const HEBREW: LanguageId = LanguageId(0x040D);
const ENGLISH: LanguageId = LanguageId(0x0409);
const SCAN_CODES: RangeInclusive<u16> = 0x01..=0x58;
const KEY_PRESSED: u8 = 0x80;
const KEEP_KEYBOARD_STATE: u32 = 0x4;
const CHARACTER_BUFFER_LENGTH: usize = 8;

type LayoutPair = (KeyboardLayout, KeyboardLayout);

#[derive(Default)]
pub struct WindowsKeyboardLayouts {
    cached: Mutex<Option<LayoutPair>>,
}

impl KeyboardLayouts for WindowsKeyboardLayouts {
    fn conversion_pair(&self) -> AppResult<LayoutPair> {
        let mut cached = self
            .cached
            .lock()
            .map_err(|error| AppError::platform(&error))?;
        if let Some(pair) = cached.as_ref() {
            return Ok(pair.clone());
        }
        Ok(cached.insert(read_pair()?).clone())
    }

    fn activate(&self, language: LanguageId) -> AppResult<()> {
        let layout = find_installed(language)?;
        let window = unsafe { GetForegroundWindow() };
        if window.is_invalid() {
            return Ok(());
        }
        unsafe {
            PostMessageW(
                Some(window),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(layout.0 as isize),
            )
        }
        .map_err(|error| AppError::platform(&error))
    }
}

fn read_pair() -> AppResult<LayoutPair> {
    let hebrew = find_installed(HEBREW)?;
    let english = find_installed(ENGLISH)?;
    Ok((read_layout(HEBREW, hebrew), read_layout(ENGLISH, english)))
}

fn find_installed(language: LanguageId) -> AppResult<HKL> {
    installed_layouts()
        .into_iter()
        .find(|layout| language_of(*layout) == language)
        .ok_or_else(|| {
            AppError::LayoutsUnavailable(format!(
                "keyboard layout {:#06x} is not installed",
                language.0
            ))
        })
}

fn installed_layouts() -> Vec<HKL> {
    let count = unsafe { GetKeyboardLayoutList(None) };
    let mut layouts = vec![HKL::default(); usize::try_from(count).unwrap_or_default()];
    let filled = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
    layouts.truncate(usize::try_from(filled).unwrap_or_default());
    layouts
}

fn language_of(layout: HKL) -> LanguageId {
    let [low, high, ..] = layout.0.addr().to_le_bytes();
    LanguageId(u16::from_le_bytes([low, high]))
}

fn read_layout(language: LanguageId, layout: HKL) -> KeyboardLayout {
    let keys = SCAN_CODES
        .flat_map(|scan_code| {
            [false, true].map(|is_shifted| KeyStroke {
                scan_code,
                is_shifted,
            })
        })
        .filter_map(|stroke| character_for(stroke, layout).map(|character| (stroke, character)));
    KeyboardLayout::new(language, keys)
}

fn character_for(stroke: KeyStroke, layout: HKL) -> Option<char> {
    let scan_code = u32::from(stroke.scan_code);
    let virtual_key = unsafe { MapVirtualKeyExW(scan_code, MAPVK_VSC_TO_VK, Some(layout)) };
    if virtual_key == 0 {
        return None;
    }
    let mut key_state = [0_u8; 256];
    if stroke.is_shifted {
        key_state[usize::from(VK_SHIFT.0)] = KEY_PRESSED;
        key_state[usize::from(VK_LSHIFT.0)] = KEY_PRESSED;
    }
    let mut buffer = [0_u16; CHARACTER_BUFFER_LENGTH];
    let written = unsafe {
        ToUnicodeEx(
            virtual_key,
            scan_code,
            &key_state,
            &mut buffer,
            KEEP_KEYBOARD_STATE,
            Some(layout),
        )
    };
    if written != 1 {
        return None;
    }
    char::from_u32(u32::from(buffer[0]))
}
