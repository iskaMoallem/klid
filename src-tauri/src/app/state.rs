use std::sync::Arc;

use crate::platform::windows::GlobalHotkeyRegistrar;
use crate::services::ActionDispatcher;

pub struct AppState {
    pub dispatcher: Arc<ActionDispatcher>,
    pub registrar: Arc<GlobalHotkeyRegistrar>,
}
