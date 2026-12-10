use std::sync::Arc;

use crate::platform::windows::GlobalHotkeyRegistrar;
use crate::services::ActionRunner;

pub struct AppState {
    pub runner: Arc<ActionRunner>,
    pub registrar: Arc<GlobalHotkeyRegistrar>,
}
