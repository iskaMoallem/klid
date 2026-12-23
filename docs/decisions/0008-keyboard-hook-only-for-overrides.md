# 0008. A keyboard hook only for overriding and recording Windows shortcuts

**Status:** Accepted

## Context

Klid registers its shortcuts with `RegisterHotKey`. Windows then tells Klid only about those exact key combinations, and Klid never sees any other key press. That is the privacy promise in the architecture document.

Windows keeps some combinations for itself, such as Win+V for the clipboard history or Win+E for File Explorer. `RegisterHotKey` cannot take these over. The only way to override them is a low-level keyboard hook (`WH_KEYBOARD_LL`), which sees every key press in the system.

## Decision

- **The hook exists only while it is needed.** A shortcut has `overrides_system`, which is set only after the user answers yes to an explicit question. `domain::active_overrides` lists the enabled, supported overriding shortcuts. When the list is empty there is no hook; when the last override is deleted or disabled, the hook is removed.
- **Routing by kind.** `ShortcutService` registers ordinary shortcuts with `HotkeyRegistrar` and hands overriding ones to the `SystemHotkeyInterceptor` port. Its `set_interceptions` replaces the whole list of `Interception`s, each a hotkey and a target: a shortcut to run, or the recorder. An empty list removes the hook.
- **Recording uses the hook too, briefly.** Windows acts on its own shortcuts before the window sees them. With Win+E, the window receives Win but never E, and File Explorer opens, so the recorder cannot record it. While the user records a hotkey, `pause_all` releases every shortcut and sets `domain::recording_interceptions`: the known Windows shortcuts, aimed at the recorder. A match is blocked and reaches the UI as the `SystemShortcutRecorded` event. Any other key press goes to the window as usual. When recording ends, `resume_all` puts the overrides back, which removes the hook if there are none. Shortcut changes saved during recording wait for `resume_all`.
- **The callback only compares.** It turns the key press into a `Hotkey` and looks it up in the list of interceptions, in memory. It never stores, logs or sends a key press that does not match. A match is blocked, its key-up and auto-repeat are blocked too, and the match goes to another thread over a channel. Everything else is passed on at once. Key presses Klid sends itself, such as its own `Ctrl+V`, carry a fixed signature in `dwExtraInfo` and are always passed on, so an override can never trigger itself. Key presses other programs or Windows inject are matched like physical ones.
- **The hook has its own thread** with a message loop, because Windows calls the hook on the thread that installed it. The callback stays short, because Windows silently removes a hook that is too slow.
- **The Start menu stays closed.** After a blocked combination with Win or Alt, the worker thread sends an unassigned key (`0xE8`), so releasing Win does not open Start and releasing Alt does not open a menu bar. Tools such as AutoHotkey do the same.
- **Some combinations cannot be overridden.** `Hotkey::is_reserved_by_system` includes Win+L, which Windows handles before any hook. Ctrl+Alt+Del cannot be expressed as a Klid hotkey at all.
- **The Copilot key is not overridden.** Windows handles it before any hook: in a test, the low-level hook received nothing when the key was pressed, while Copilot opened. It was tested again after the hook stopped passing on injected key presses other than Klid's own, with the same result. So it is not in `domain::system_shortcuts`. What Klid wants from the key is to open its own search window, not to run a shortcut. The supported way is to register Klid as a Copilot key provider (`com.microsoft.windows.copilotkeyprovider`), which the user then picks in Windows settings. That requires packaging Klid as a signed MSIX, so it belongs to the distribution stage.
- **The list of known Windows shortcuts lives in `domain::system_shortcuts`** and reaches the UI as the generated `SYSTEM_SHORTCUTS` constant. The UI asks before overriding one of them, and names them from `he.ts`.

## Consequences

- With no overriding shortcut, Klid behaves exactly as before: `RegisterHotKey` only.
- With one, every key press passes through Klid's process. The settings page shows whether the hook is active and which shortcuts need it.
- While a hotkey is being recorded, the hook is active even with no override. It starts only when the user clicks to record, and it stops when recording ends.
- Settings move to version 3, which adds `overridesSystem` to every shortcut. An older Klid opens the file read only and cannot drop the flag.
- The hook cannot be unit tested. Matching is tested through `active_overrides`, `recording_interceptions` and the virtual-key mapping, and the hook itself is covered by the manual checklist.
