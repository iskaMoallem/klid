#![expect(
    dead_code,
    reason = "the shortcut editing API is called by UI commands added in stage 1c"
)]

mod app;
mod domain;
mod error;
mod platform;
mod services;
mod storage;

pub use app::run;
