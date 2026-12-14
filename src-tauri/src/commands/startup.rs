#![expect(
    clippy::needless_pass_by_value,
    reason = "Tauri injects State into commands by value"
)]

use tauri::State;

use crate::services::StartupReport;

#[tauri::command]
pub fn startup_report(report: State<'_, StartupReport>) -> StartupReport {
    report.inner().clone()
}
