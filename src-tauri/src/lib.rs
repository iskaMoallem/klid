#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the core is connected to the app layer in stage 1b"
    )
)]

mod domain;
mod error;
mod services;
mod storage;

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}
