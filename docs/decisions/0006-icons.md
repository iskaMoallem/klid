# 0006. Icon: a key with the name, a nameless version for small sizes, tray by taskbar colour

**Status:** Accepted

## Context

Klid's icon is a keyboard key with the name written on it. Windows shows the application icon at many sizes, from 16 px in the taskbar and title bar up to 256 px on the desktop and in the installer. The tray icon sits on the taskbar, which is light or dark depending on the user's Windows colour settings.

## Decision

- **The icon sizes are designed by hand, not generated with `tauri icon`.** `tauri icon` scales one image down to every size, so the name would appear in the smallest sizes too, as an unreadable smudge. `src-tauri/icons/icon.ico` holds every size from 16 to 256 px, each made for its size.
- **The name appears from 64 px up.** Below 64 px the letters are only a few pixels tall and blur together. The small sizes show only the key, which stays recognisable. The design sources in `design/icons/` hold both versions, with the lettering already converted to shapes, so they do not depend on a font.
- **The tray icon follows the taskbar colour.** There are two tray icons: a black key for a light taskbar and a white key for a dark one. The colour is read from the registry, in `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, value `SystemUsesLightTheme`. This is the setting that controls the taskbar itself, separate from the app colour setting (`AppsUseLightTheme`), so it is the right one for an icon that sits on the taskbar. A missing or unreadable value means dark, which is the Windows default.
- **Changes are followed live.** A background thread waits on `RegNotifyChangeKeyValue` and swaps the tray icon as soon as the user changes the colour, without restarting Klid.
- `domain::TaskbarTheme` chooses the icon, `services::ports::TaskbarThemeSource` describes the source, and `platform::windows::RegistryTaskbarTheme` reads the registry. Parsing the value is a pure function, tested for `0`, `1` and a missing value.
- The Microsoft Store and macOS icons are removed, since Klid ships neither.

## Consequences

- The icon is readable at every size Windows uses.
- The tray icon stays visible on both light and dark taskbars.
- Changing the icon means updating every size by hand from the design sources, not running one command.
- Watching the registry costs one thread that sleeps until the setting changes.
