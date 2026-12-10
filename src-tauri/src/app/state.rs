use std::sync::Arc;

use crate::platform::windows::GlobalHotkeyRegistrar;
use crate::services::{ActionRunner, ShortcutService};

pub struct AppState {
    pub shortcuts: Arc<ShortcutService>,
    pub runner: Arc<ActionRunner>,
    pub registrar: Arc<GlobalHotkeyRegistrar>,
}
