mod json_settings_store;

#[expect(unused_imports, reason = "the app layer starts using this in stage 1b")]
pub use json_settings_store::JsonSettingsStore;
