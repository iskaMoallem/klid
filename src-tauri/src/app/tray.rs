use tauri::AppHandle;
use tauri::image::Image;
use tauri::menu::{Menu, MenuEvent, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::window::show_main_window;
use crate::domain::{TaskbarTheme, TrayIconStyle};

const TRAY_ID: &str = "main";
const TOOLTIP: &str = "Klid";
const OPEN_ITEM_ID: &str = "open";
const QUIT_ITEM_ID: &str = "quit";
const OPEN_ITEM_LABEL: &str = "פתח";
const QUIT_ITEM_LABEL: &str = "יציאה";
const BLACK_ICON: &[u8] = include_bytes!("../../icons/tray/tray-black.ico");
const WHITE_ICON: &[u8] = include_bytes!("../../icons/tray/tray-white.ico");

pub fn create_tray(app: &AppHandle, theme: TaskbarTheme) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN_ITEM_ID, OPEN_ITEM_LABEL, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ITEM_ID, QUIT_ITEM_LABEL, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(tray_icon(theme)?)
        .tooltip(TOOLTIP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu_event(app, &event))
        .on_tray_icon_event(|tray, event| handle_tray_icon_event(tray, &event))
        .build(app)?;
    Ok(())
}

pub fn follow_taskbar_theme(app: &AppHandle, theme: TaskbarTheme) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Err(error) = tray_icon(theme).and_then(|icon| tray.set_icon(Some(icon))) {
        eprintln!("the tray icon could not be updated: {error}");
    }
}

fn tray_icon(theme: TaskbarTheme) -> tauri::Result<Image<'static>> {
    let bytes = match theme.tray_icon_style() {
        TrayIconStyle::Black => BLACK_ICON,
        TrayIconStyle::White => WHITE_ICON,
    };
    Image::from_bytes(bytes)
}

fn handle_menu_event(app: &AppHandle, event: &MenuEvent) {
    match event.id().as_ref() {
        OPEN_ITEM_ID => show_main_window(app),
        QUIT_ITEM_ID => app.exit(0),
        _ => {}
    }
}

fn handle_tray_icon_event(tray: &TrayIcon, event: &TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = *event
    {
        show_main_window(tray.app_handle());
    }
}
