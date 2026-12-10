mod action_runner;
#[cfg(test)]
mod fakes;
pub mod ports;
mod shortcut_service;

pub use action_runner::ActionRunner;
#[expect(unused_imports, reason = "the shortcut commands use it in stage 1c")]
pub use shortcut_service::ShortcutDraft;
pub use shortcut_service::{RegistrationFailure, ShortcutService};
