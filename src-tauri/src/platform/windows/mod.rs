mod clipboard;
mod clipboard_text_output;
mod global_hotkey_registrar;
#[expect(
    unsafe_code,
    reason = "simulating key presses requires Win32 FFI calls"
)]
mod keyboard;

pub use clipboard_text_output::ClipboardTextOutput;
pub use global_hotkey_registrar::GlobalHotkeyRegistrar;
