mod action_runner;
#[cfg(test)]
mod fakes;
pub mod ports;
mod shortcut_service;

#[expect(
    unused_imports,
    reason = "the app layer starts using these in stage 1b"
)]
pub use action_runner::ActionRunner;
#[expect(
    unused_imports,
    reason = "the app layer starts using these in stage 1b"
)]
pub use shortcut_service::{RegistrationFailure, ShortcutDraft, ShortcutService};
