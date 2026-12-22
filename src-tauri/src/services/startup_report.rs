use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StartupReport {
    pub corrupt_settings_backup: Option<String>,
    pub newer_settings_version: Option<u32>,
    pub shows_welcome: bool,
}
