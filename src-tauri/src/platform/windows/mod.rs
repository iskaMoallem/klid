mod clipboard;
#[expect(
    unsafe_code,
    reason = "saving and restoring every clipboard format requires Win32 FFI calls"
)]
mod clipboard_snapshot;
mod clipboard_text_output;
mod clipboard_text_selection;
mod global_hotkey_registrar;
#[expect(
    unsafe_code,
    reason = "simulating key presses requires Win32 FFI calls"
)]
mod keyboard;
#[expect(
    unsafe_code,
    reason = "reading and switching keyboard layouts requires Win32 FFI calls"
)]
mod keyboard_layouts;

pub use clipboard_text_output::ClipboardTextOutput;
pub use clipboard_text_selection::ClipboardTextSelection;
pub use global_hotkey_registrar::GlobalHotkeyRegistrar;
pub use keyboard_layouts::WindowsKeyboardLayouts;
