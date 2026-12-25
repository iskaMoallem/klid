# Decisions

Each record explains one decision: the context, what was decided, and the consequences. A new decision gets the next number.

| ADR                                                     | Decision                                                                                                |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| [0001](0001-no-code-comments.md)                        | No comments in code: clarity comes from names and types, the why goes here and in commits.              |
| [0002](0002-layered-architecture.md)                    | Layered architecture with ports, so the core is tested without Windows.                                 |
| [0003](0003-generated-bindings.md)                      | TypeScript bindings are generated from Rust, with a pinned tauri-specta.                                |
| [0004](0004-layout-map-from-windows.md)                 | Keyboard layout tables are read from the layouts installed in Windows.                                  |
| [0005](0005-restore-every-clipboard-format.md)          | Every clipboard format is saved and restored around an action.                                          |
| [0006](0006-icons.md)                                   | The icon is a key with the name, a nameless version for small sizes, and a tray icon by taskbar colour. |
| [0007](0007-settings-versions-and-unknown-shortcuts.md) | The settings file has versions, and what an older Klid does not understand is kept.                     |
| [0008](0008-keyboard-hook-only-for-overrides.md)        | A low-level keyboard hook runs only for overriding and recording Windows shortcuts.                     |
| [0009](0009-enforced-boundaries.md)                     | Layer and feature boundaries are checked by ESLint and a Rust test, not only described.                 |
