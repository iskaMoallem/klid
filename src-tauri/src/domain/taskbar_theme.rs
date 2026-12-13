#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarTheme {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayIconStyle {
    Black,
    White,
}

impl TaskbarTheme {
    #[must_use]
    pub const fn tray_icon_style(self) -> TrayIconStyle {
        match self {
            Self::Light => TrayIconStyle::Black,
            Self::Dark => TrayIconStyle::White,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TaskbarTheme, TrayIconStyle};

    #[test]
    fn a_light_taskbar_gets_the_black_icon() {
        assert_eq!(TaskbarTheme::Light.tray_icon_style(), TrayIconStyle::Black);
    }

    #[test]
    fn a_dark_taskbar_gets_the_white_icon() {
        assert_eq!(TaskbarTheme::Dark.tray_icon_style(), TrayIconStyle::White);
    }
}
