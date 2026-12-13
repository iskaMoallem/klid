use std::sync::mpsc;
use std::thread;

use ::windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, KEY_QUERY_VALUE, REG_NOTIFY_CHANGE_LAST_SET,
    RRF_RT_REG_DWORD, RegCloseKey, RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW,
};
use ::windows::core::{PCWSTR, w};

use crate::domain::TaskbarTheme;
use crate::error::{AppError, AppResult};
use crate::services::ports::{TaskbarThemeListener, TaskbarThemeSource};

const PERSONALIZE_KEY: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
const LIGHT_THEME_VALUE: PCWSTR = w!("SystemUsesLightTheme");
const WATCHER_THREAD_NAME: &str = "taskbar-theme";

pub struct RegistryTaskbarTheme;

impl TaskbarThemeSource for RegistryTaskbarTheme {
    fn current(&self) -> TaskbarTheme {
        theme_from_flag(
            PersonalizeKey::open()
                .ok()
                .and_then(|key| key.light_theme_flag()),
        )
    }

    fn watch(&self, on_change: TaskbarThemeListener) -> AppResult<()> {
        let (report_opened, opened) = mpsc::channel();
        thread::Builder::new()
            .name(WATCHER_THREAD_NAME.to_owned())
            .spawn(move || match PersonalizeKey::open() {
                Ok(key) => {
                    let _ = report_opened.send(Ok(()));
                    watch_key(&key, on_change.as_ref());
                }
                Err(error) => {
                    let _ = report_opened.send(Err(error));
                }
            })
            .map_err(|error| AppError::platform(&error))?;
        opened.recv().map_err(|error| AppError::platform(&error))?
    }
}

fn watch_key(key: &PersonalizeKey, on_change: &dyn Fn(TaskbarTheme)) {
    let mut last = theme_from_flag(key.light_theme_flag());
    while key.wait_for_change().is_ok() {
        let theme = theme_from_flag(key.light_theme_flag());
        if theme != last {
            last = theme;
            on_change(theme);
        }
    }
}

fn theme_from_flag(flag: Option<u32>) -> TaskbarTheme {
    match flag {
        Some(0) | None => TaskbarTheme::Dark,
        Some(_) => TaskbarTheme::Light,
    }
}

struct PersonalizeKey(HKEY);

impl PersonalizeKey {
    fn open() -> AppResult<Self> {
        let mut key = HKEY::default();
        unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PERSONALIZE_KEY,
                None,
                KEY_QUERY_VALUE | KEY_NOTIFY,
                &raw mut key,
            )
        }
        .ok()
        .map_err(|error| AppError::platform(&error))?;
        Ok(Self(key))
    }

    fn light_theme_flag(&self) -> Option<u32> {
        let mut value = 0_u32;
        let mut size = u32::try_from(size_of::<u32>()).ok()?;
        unsafe {
            RegGetValueW(
                self.0,
                PCWSTR::null(),
                LIGHT_THEME_VALUE,
                RRF_RT_REG_DWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&raw mut size),
            )
        }
        .ok()
        .ok()?;
        Some(value)
    }

    fn wait_for_change(&self) -> AppResult<()> {
        unsafe { RegNotifyChangeKeyValue(self.0, false, REG_NOTIFY_CHANGE_LAST_SET, None, false) }
            .ok()
            .map_err(|error| AppError::platform(&error))
    }
}

impl Drop for PersonalizeKey {
    fn drop(&mut self) {
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::theme_from_flag;
    use crate::domain::TaskbarTheme;

    #[test]
    fn zero_means_a_dark_taskbar() {
        assert_eq!(theme_from_flag(Some(0)), TaskbarTheme::Dark);
    }

    #[test]
    fn one_means_a_light_taskbar() {
        assert_eq!(theme_from_flag(Some(1)), TaskbarTheme::Light);
    }

    #[test]
    fn a_missing_value_means_a_dark_taskbar() {
        assert_eq!(theme_from_flag(None), TaskbarTheme::Dark);
    }
}
