use std::thread;
use std::time::{Duration, Instant};

use ::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_C, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    VK_V,
};

use crate::domain::{Modifier, Modifiers};
use crate::error::{AppError, AppResult};

const MENU_MASK_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
const KLID_INPUT_SIGNATURE: usize = 0x4B4C_4944;
const MODIFIER_KEYS: [VIRTUAL_KEY; 5] = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];
const RELEASE_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

#[derive(Clone, Copy)]
enum KeyDirection {
    Down,
    Up,
}

pub fn wait_for_modifiers_release() -> AppResult<()> {
    let deadline = Instant::now() + RELEASE_TIMEOUT;
    while MODIFIER_KEYS.into_iter().any(is_key_down) {
        if Instant::now() >= deadline {
            return Err(AppError::Platform(
                "modifier keys were not released in time".to_owned(),
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
    Ok(())
}

pub const fn is_sent_by_klid(is_injected: bool, extra_info: usize) -> bool {
    is_injected && extra_info == KLID_INPUT_SIGNATURE
}

pub fn pressed_modifiers() -> Modifiers {
    [
        (Modifier::Ctrl, is_key_down(VK_CONTROL)),
        (Modifier::Alt, is_key_down(VK_MENU)),
        (Modifier::Shift, is_key_down(VK_SHIFT)),
        (Modifier::Win, is_key_down(VK_LWIN) || is_key_down(VK_RWIN)),
    ]
    .into_iter()
    .filter_map(|(modifier, is_down)| is_down.then_some(modifier))
    .collect()
}

pub fn send_menu_mask() -> AppResult<()> {
    send_all(&[
        key_input(MENU_MASK_KEY, KeyDirection::Down),
        key_input(MENU_MASK_KEY, KeyDirection::Up),
    ])
}

pub fn send_copy() -> AppResult<()> {
    send_control_combination(VK_C)
}

pub fn send_paste() -> AppResult<()> {
    send_control_combination(VK_V)
}

fn send_control_combination(key: VIRTUAL_KEY) -> AppResult<()> {
    let inputs = [
        key_input(VK_CONTROL, KeyDirection::Down),
        key_input(key, KeyDirection::Down),
        key_input(key, KeyDirection::Up),
        key_input(VK_CONTROL, KeyDirection::Up),
    ];
    send_all(&inputs)
}

fn send_all(inputs: &[INPUT]) -> AppResult<()> {
    let input_size =
        i32::try_from(size_of::<INPUT>()).map_err(|error| AppError::platform(&error))?;
    let sent = send_inputs(inputs, input_size);
    if usize::try_from(sent).is_ok_and(|count| count == inputs.len()) {
        Ok(())
    } else {
        Err(AppError::Platform(
            "the simulated key presses were blocked".to_owned(),
        ))
    }
}

fn key_input(key: VIRTUAL_KEY, direction: KeyDirection) -> INPUT {
    let flags = match direction {
        KeyDirection::Down => KEYBD_EVENT_FLAGS(0),
        KeyDirection::Up => KEYEVENTF_KEYUP,
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                dwExtraInfo: KLID_INPUT_SIGNATURE,
                ..KEYBDINPUT::default()
            },
        },
    }
}

fn is_key_down(key: VIRTUAL_KEY) -> bool {
    async_key_state(key) < 0
}

fn async_key_state(key: VIRTUAL_KEY) -> i16 {
    unsafe { GetAsyncKeyState(i32::from(key.0)) }
}

fn send_inputs(inputs: &[INPUT], input_size: i32) -> u32 {
    unsafe { SendInput(inputs, input_size) }
}

#[cfg(test)]
mod tests {
    use super::{KLID_INPUT_SIGNATURE, is_sent_by_klid};

    #[test]
    fn key_presses_klid_sends_are_recognised() {
        assert!(is_sent_by_klid(true, KLID_INPUT_SIGNATURE));
    }

    #[test]
    fn key_presses_other_programs_inject_are_not_klids() {
        assert!(!is_sent_by_klid(true, 0));
    }

    #[test]
    fn a_physical_key_press_is_never_klids() {
        assert!(!is_sent_by_klid(false, KLID_INPUT_SIGNATURE));
    }
}
