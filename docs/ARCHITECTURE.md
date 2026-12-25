# Klid Architecture

This document defines how Klid is structured and how code is written in it.
Every change follows it. When the code and this document disagree, fix one of them in the same change.

## Goals

- One source of truth for every concept.
- Logic that can be tested without Windows or Tauri.
- Code that explains itself through structure and names.

---

## Code style

### No comments

Source and configuration files contain no comments of any kind: no `//`, no `///`, no `//!`, no `/* */`, no `#` comments in TOML or YAML, no `{/* */}` in JSX.

Clarity comes from:

- **Names** that state intent: `wait_for_modifiers_release`, not `wait`.
- **Small functions** that do one thing. A function that needs a comment is split until it does not.
- **Types** that make invalid states impossible: `ShortcutId`, not `String`.
- **Files** with one responsibility.

The reasons behind decisions live in `docs/decisions/` and in commit messages, never in the code.

Required attributes (`#![cfg_attr(...)]`, `#[derive(...)]`, `#[cfg(test)]`) are code, not comments, and stay.

### No duplication

- A type is defined once, in Rust. TypeScript types and command functions are generated into `src/bindings.ts`.
- A user-facing string is defined once, in `src/i18n/he.ts`. The only exception is the native tray menu, which is built in Rust before any web view exists; its labels are constants in `app/tray.rs`.
- A key name is defined once, in `domain::key`. The UI receives the list from Rust.
- Shared logic is extracted the second time it appears, not the third.

### Rust rules

- `unwrap`, `expect` and `panic!` are forbidden outside tests. Errors propagate with `?` as `AppError`.
- `unsafe` is forbidden in the crate root and allowed only inside `platform::windows`. Each `unsafe` block sits alone in a function of a few lines whose name states what it does.
- Public items are the exception. Everything starts private and is opened only when another module needs it.
- Lint configuration lives in `src-tauri/Cargo.toml`:

```toml
[lints.rust]
unsafe_code = "deny"

[lints.clippy]
pedantic = { level = "deny", priority = -1 }
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
missing_errors_doc = "allow"
missing_panics_doc = "allow"
module_name_repetitions = "allow"
```

### TypeScript rules

- `strict` mode. No `any`. No non-null assertions.
- Components are function components, one per file, file named after the component.
- Components render. Data access lives in hooks. Pure helpers live in `src/lib/`.
- `src/bindings.ts` is generated, never edited, and excluded from lint and formatting.

### Naming

| Kind      | Rust                     | TypeScript                                                  |
| --------- | ------------------------ | ----------------------------------------------------------- |
| Types     | `PascalCase` noun        | `PascalCase` noun                                           |
| Functions | `snake_case` verb phrase | `camelCase` verb phrase                                     |
| Booleans  | `is_`, `has_`, `can_`    | `is`, `has`, `can`                                          |
| Files     | `snake_case.rs`          | components `PascalCase.tsx`, everything else `camelCase.ts` |
| Hooks     |                          | `useNoun`                                                   |

No abbreviations except universal ones (`id`, `ui`).

---

## Layers

```
            commands ─────┐
                          ▼
  app ──► services ──► domain
             ▲
   platform ─┤ implements ports
   storage ──┘
```

| Layer      | Knows about                                         | Never knows about                   |
| ---------- | --------------------------------------------------- | ----------------------------------- |
| `domain`   | `std`, `serde`, `specta`                            | Tauri, Windows, files, other layers |
| `services` | `domain`, its own `ports`, `serde`, `specta`        | Tauri, Windows, files               |
| `storage`  | `domain`, `services::ports`                         | Tauri, Windows                      |
| `platform` | `domain`, `services::ports`, Windows, Tauri plugins | `storage`, `commands`               |
| `commands` | `services`, `domain`, `error`                       | `platform`, `storage`               |
| `app`      | everything                                          |                                     |

`app` is the only place where concrete implementations are created and connected.

`src-tauri/tests/layers.rs` enforces this table: it reads every file of a layer with `syn` and fails when a `use` or a path reaches a layer or crate that the layer never knows about. See [decision 0009](decisions/0009-enforced-boundaries.md).

### Ports

`services::ports` defines the traits that services depend on. `platform` and `storage` implement them. Tests implement them with in-memory fakes.

| Port                      | Responsibility                                                          | Implementation                               |
| ------------------------- | ----------------------------------------------------------------------- | -------------------------------------------- |
| `SettingsStore`           | Load and save `Settings`                                                | `storage::JsonSettingsStore`                 |
| `HotkeyRegistrar`         | Register and unregister global hotkeys                                  | `platform::windows::GlobalHotkeyRegistrar`   |
| `SystemHotkeyInterceptor` | Take over Windows shortcuts the user chose to override, or is recording | `platform::windows::KeyboardHookInterceptor` |
| `TextOutput`              | Deliver text to the focused application                                 | `platform::windows::ClipboardTextOutput`     |
| `TextSelection`           | Read and replace the selected text                                      | `platform::windows::ClipboardTextSelection`  |
| `KeyboardLayouts`         | Provide the layouts to convert between                                  | `platform::windows::WindowsKeyboardLayouts`  |
| `TaskbarThemeSource`      | Read the taskbar theme and report changes                               | `platform::windows::RegistryTaskbarTheme`    |
| `Autostart`               | Turn launching with Windows on or off                                   | `platform::windows::PluginAutostart`         |
| `FolderOpener`            | Open a folder in File Explorer                                          | `platform::windows::PluginFolderOpener`      |

The tray icon follows the taskbar: a black key on a light taskbar, a white key on a dark one. See [decision 0006](decisions/0006-icons.md).

---

## Directory layout

```
src-tauri/src/
├── main.rs
├── lib.rs
├── error.rs
├── app/
│   ├── mod.rs
│   ├── state.rs
│   ├── launch.rs
│   ├── window.rs
│   └── tray.rs
├── domain/
│   ├── mod.rs
│   ├── key.rs
│   ├── modifiers.rs
│   ├── hotkey.rs
│   ├── action.rs
│   ├── layout/
│   │   ├── mod.rs
│   │   ├── keyboard_layout.rs
│   │   └── layout_converter.rs
│   ├── shortcut.rs
│   ├── system_shortcut.rs
│   ├── preferences.rs
│   ├── settings.rs
│   └── taskbar_theme.rs
├── services/
│   ├── mod.rs
│   ├── ports.rs
│   ├── shared_settings.rs
│   ├── shortcut_service.rs
│   ├── preferences_service.rs
│   ├── settings_folder.rs
│   ├── startup_report.rs
│   └── action_runner.rs
├── storage/
│   ├── mod.rs
│   ├── json_settings_store.rs
│   ├── migration.rs
│   └── unsupported_actions.rs
├── platform/
│   ├── mod.rs
│   └── windows/
│       ├── mod.rs
│       ├── global_hotkey_registrar.rs
│       ├── clipboard_text_output.rs
│       ├── clipboard_text_selection.rs
│       ├── clipboard.rs
│       ├── clipboard_snapshot.rs
│       ├── keyboard.rs
│       ├── keyboard_hook.rs
│       ├── virtual_keys.rs
│       ├── keyboard_layouts.rs
│       ├── plugin_autostart.rs
│       ├── plugin_folder_opener.rs
│       └── registry_taskbar_theme.rs
└── commands/
    ├── mod.rs
    ├── shortcuts.rs
    ├── preferences.rs
    ├── settings_folder.rs
    └── startup.rs

src/
├── main.tsx
├── bindings.ts
├── app/
│   ├── App.tsx
│   ├── queryClient.ts
│   ├── routes.ts
│   ├── shell/
│   │   ├── AppShell.tsx
│   │   ├── Sidebar.tsx
│   │   └── navIcons.tsx
│   └── theme/
│       ├── resolveTheme.ts
│       ├── systemTheme.ts
│       ├── applyTheme.ts
│       └── useAppliedTheme.ts
├── features/
│   ├── shortcuts/
│   │   ├── index.ts
│   │   ├── ShortcutsPage.tsx
│   │   ├── ShortcutList.tsx
│   │   ├── ShortcutRow.tsx
│   │   ├── useShortcuts.ts
│   │   ├── editor/
│   │   │   ├── EditorDialog.tsx
│   │   │   ├── ShortcutFields.tsx
│   │   │   ├── useShortcutDraft.ts
│   │   │   ├── OverrideQuestion.tsx
│   │   │   └── DeleteConfirmation.tsx
│   │   └── actions/
│   │       ├── actionTypes.ts
│   │       ├── actionForms.ts
│   │       ├── ActionForm.tsx
│   │       ├── PasteTextFields.tsx
│   │       ├── FixLayoutFields.tsx
│   │       └── describeAction.ts
│   ├── tools/
│   │   ├── ToolsPage.tsx
│   │   └── ToolCard.tsx
│   ├── settings/
│   │   ├── SettingsPage.tsx
│   │   ├── SettingsSection.tsx
│   │   ├── SettingRow.tsx
│   │   ├── KeyboardListeningRow.tsx
│   │   └── listeningShortcuts.ts
│   ├── about/
│   │   └── AboutPage.tsx
│   ├── welcome/
│   │   ├── WelcomeScreen.tsx
│   │   ├── IntroStep.tsx
│   │   ├── FirstShortcutStep.tsx
│   │   ├── ReadyStep.tsx
│   │   ├── TrayIllustration.tsx
│   │   └── ProgressDots.tsx
│   ├── closeNotice/
│   │   ├── useCloseNotice.ts
│   │   └── shouldNotify.ts
│   └── startup/
├── components/
│   ├── Page.tsx
│   ├── Dialog.tsx
│   ├── HotkeyKeys.tsx
│   ├── SegmentedControl.tsx
│   ├── ExternalLink.tsx
│   ├── Wordmark.tsx
│   ├── QueryStatus.tsx
│   ├── HotkeyRecorder.tsx
│   ├── Button.tsx
│   ├── TextField.tsx
│   └── Switch.tsx
├── hooks/
│   ├── usePreferences.ts
│   ├── useSupportedKeys.ts
│   ├── useHotkeysPaused.ts
│   └── useRecordedSystemShortcut.ts
├── lib/
│   ├── links.ts
│   ├── formatHotkey.ts
│   ├── systemShortcuts.ts
│   ├── readHotkey.ts
│   └── errorMessage.ts
├── i18n/
│   └── he.ts
├── test/
│   └── setup.ts
└── styles/
    ├── tokens.css
    └── global.css
```

**Pages and navigation:** `app/routes.ts` is the one list of pages. `Sidebar` and the `Routes` in `AppShell` are both built from it, so a new page is one entry. Routing uses `MemoryRouter` from `react-router`, since a desktop window has no address bar.

**Theme:** every colour, space and radius is a variable in `styles/tokens.css`. The light values come from the mockups; the dark values are under `[data-theme="dark"]`. `useAppliedTheme` resolves the `theme` preference with `resolveTheme`, following `prefers-color-scheme` live when it is `System`, and sets `data-theme` on the root element. `main.tsx` applies the system theme before the first render, so the window does not flash.

**Preferences** are saved as soon as they change, with no save button. `useSetPreferences` shows the new value at once and puts the previous one back if saving fails, and the page shows why.

**Welcome screen:** `AppShell` shows `WelcomeScreen` instead of the sidebar and pages when `StartupReport::shows_welcome` is true and `onboarding_completed` is still false, and shows nothing until both are known. The first-shortcut step uses the same `useShortcutDraft` and `ShortcutFields` as `EditorDialog`, so the fields and their checks exist once.

**Close notice:** when the window is hidden, the core emits the typed `WindowHidden` event (`window-hidden`). `useCloseNotice` listens for it and, if `notify_on_close` is on, shows a Windows notification through `tauri-plugin-notification`, at most once per launch. The text lives in `he.ts` like all other UI text, which is why the UI sends it and not the core.

**Opening things outside the window:** the settings folder is opened by the `open_settings_folder` command, which asks `SettingsStore` for its folder, so the UI never builds or sees a path. Links open in the default browser through `tauri-plugin-opener`; the capability in `src-tauri/capabilities/default.json` allows only the project's GitHub addresses.

**Boundaries:** `components/` never imports from `features/` or `app/`. A feature never reaches into another feature's files: what a feature shares is exported from its `index.ts`, and the others import only that. `app/` puts the pages together and may import any feature. ESLint enforces these rules with `no-restricted-imports`, and checks accessibility with `eslint-plugin-jsx-a11y-x`.

A component's styles sit beside it in `Name.css`, use only the variables from `tokens.css`, and use logical properties (`inset-inline-start`, `text-align: start`) so the layout follows `dir="rtl"`.

### Bindings

`commands::builder` lists every command once. A debug run writes `src/bindings.ts` from it, and a Rust test fails when the committed file is stale. See [decision 0003](decisions/0003-generated-bindings.md).

Tests sit next to the code they test: Rust in a `#[cfg(test)] mod tests` at the end of the file, TypeScript in `Name.test.ts` beside `Name.ts`.

---

## Domain model

| Type          | Shape                                                                                               | Rules                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Key`         | enum of physical keys, named after `KeyboardEvent.code` (`Digit2`, `KeyA`, `F23`)                   | Physical key, independent of keyboard layout                                                                                                                                            |
| `Modifiers`   | set of `Ctrl`, `Alt`, `Shift`, `Win`                                                                |                                                                                                                                                                                         |
| `Hotkey`      | `Modifiers` + `Key`                                                                                 | Parsed from and displayed as `Ctrl+Shift+Digit2`. Requires at least one of `Ctrl`, `Alt`, `Win`, unless the key is `F13`–`F24`                                                          |
| `Action`      | enum: `PasteText { text }`, `FixLayout { switch_language }`, `Unsupported`                          | New behaviour is a new variant, never a flag. Fields only configure their own variant. `Unsupported` holds an action from a newer version as its original JSON, and is never registered |
| `ShortcutId`  | newtype over a UUID                                                                                 |                                                                                                                                                                                         |
| `Shortcut`    | `id`, `label`, `hotkey`, `action`, `is_enabled`, `overrides_system`                                 | `overrides_system` is set only after the user agrees to override a Windows shortcut. See [decision 0008](decisions/0008-keyboard-hook-only-for-overrides.md)                            |
| `Preferences` | `launch_at_startup`, `notify_on_close`, `theme` (`System`, `Light`, `Dark`), `onboarding_completed` | Windows starts Klid only when `launch_at_startup && onboarding_completed`, applied on every start and every change, in installed builds only                                            |
| `Settings`    | `version`, `shortcuts`, `preferences`                                                               | `version` increases with every format change, with a migration                                                                                                                          |

---

## Data flow

**Reserved hotkeys:** Ctrl with A, C, F, N, O, P, S, T, V, W, X, Y or Z, and Alt+F4, are editing and window commands that every program relies on. Win+L locks the computer, and Windows handles it before any program. `Hotkey::is_reserved_by_system` defines them, and `ShortcutService` refuses to save or register them. The rule is not part of parsing, so an older settings file that contains one still loads, and the shortcut is skipped at registration. Overriding a Windows shortcut is a separate, explicit feature.

**Overriding a Windows shortcut:** a shortcut with `overrides_system` is not registered with `HotkeyRegistrar`. `ShortcutService` hands every active override to `SystemHotkeyInterceptor`, which installs a low-level keyboard hook only while that list is not empty. See [decision 0008](decisions/0008-keyboard-hook-only-for-overrides.md).

**Changing a shortcut:**
`ShortcutEditor` → `useShortcuts` → generated command → `commands::shortcuts` → `ShortcutService` → validate → `HotkeyRegistrar` → `SettingsStore` → result back to the UI.

The registrar runs before the store, so a hotkey that is taken by another program is never saved.

**Pressing a shortcut:**
Windows → `GlobalHotkeyRegistrar` (or `KeyboardHookInterceptor`, for an override) → `ShortcutId` → `ActionDispatcher` → `ActionRunner` on its one worker thread → the ports the action needs (`TextOutput` for `PasteText`; `KeyboardLayouts` and `TextSelection` for `FixLayout`).

**Fixing the layout:** `ActionRunner` reads the two layouts and the selected text, `LayoutConverter` detects the source layout and converts, `TextSelection` replaces the selection, and, when `switch_language` is set, `KeyboardLayouts` switches the keyboard of the foreground window to the target layout. See [decision 0004](decisions/0004-layout-map-from-windows.md).

**The clipboard:** pasting and reading the selection both go through `platform::windows::clipboard`. A `ClipboardSnapshot` saves every clipboard format first (text, formatting, images, files) and restores it on `Drop`, so it is restored even when the action fails. See [decision 0005](decisions/0005-restore-every-clipboard-format.md). The selection is read by sending `Ctrl+C` and waiting for `GetClipboardSequenceNumber` to change. No change means nothing was selected.

**Recording a hotkey in the UI:**
`HotkeyRecorder` calls `pause_hotkeys` while it listens and `resume_hotkeys` when it finishes, so an existing shortcut does not fire while it is being re-recorded. While paused, the keyboard hook catches only the known Windows shortcuts, which Windows would otherwise act on first, and sends each one to the recorder as the `SystemShortcutRecorded` event (`useRecordedSystemShortcut`). See [decision 0008](decisions/0008-keyboard-hook-only-for-overrides.md).

When a hotkey is recorded, `useShortcutDraft` looks it up in `SYSTEM_SHORTCUTS`. A Windows shortcut gets a question before it can be saved: yes sets `overridesSystem`, no puts the previous hotkey back. Any other hotkey goes to `check_hotkey`, which tries to register it for a moment, so a hotkey taken by another program is reported while recording and not only on save.

**Keyboard listening in settings:** the Privacy section shows whether the hook is active and lists the shortcuts that need it, computed by `listeningShortcuts` from the same shortcuts and registration failures as the list.

---

## Adding an action

`PasteText` is the only action the user creates many of; they appear in the shortcut list. Every other action is a **tool**: it appears once on the tools page, as a `ToolCard`, and the user only assigns it a hotkey and its options. The fix-layout action is the worked example. A new action touches exactly these places:

1. **Domain:** a variant in `domain::action::Action`, with the fields that configure it.
2. **Storage:** its type name in `SUPPORTED_TYPES` in `storage::unsupported_actions`. A test fails until it is there.
3. **Runner:** a branch in `ActionRunner::run`. If it needs something from Windows, a port in `services::ports`, a fake in `services::fakes`, an implementation in `platform::windows`, and the wiring in `ActionPorts` and `app::start`.
4. **Bindings:** `npm run bindings`.
5. **UI:** its empty value in `actions/actionTypes.ts`, its validation in `actionProblem`, its fields component in `actions/`, entered in `actionForms`, and its description in `describeAction`. `EditorDialog` shows the fields from `actionForms` for new shortcuts, edited shortcuts and tools alike, so the dialog itself does not change.
6. **Texts:** its name in `he.actions.types`, and for a tool its badge and description in `he.tools.cards`, plus any new strings and error kinds in `he.ts`.

Steps 5 and 6 are enforced by TypeScript: `actionForms` is typed as a map from every action type to its fields component, so an action type without an empty value, a form, a description or a name does not compile.

---

## Errors

`error::AppError` is the only error type that crosses a layer boundary. It derives `thiserror::Error` and serializes to the UI as `{ kind, detail }`.

| Kind                 | When                                                          |
| -------------------- | ------------------------------------------------------------- |
| `InvalidHotkey`      | The hotkey breaks a domain rule                               |
| `DuplicateHotkey`    | Another Klid shortcut already uses it                         |
| `HotkeyTaken`        | Windows or another program already owns it                    |
| `ReservedHotkey`     | The hotkey is a system or editing command                     |
| `ShortcutNotFound`   | Unknown `ShortcutId`                                          |
| `LayoutsUnavailable` | The Hebrew or English keyboard is missing                     |
| `UnsupportedAction`  | The shortcut's action comes from a newer version              |
| `NewerSettings`      | The settings file is from a newer version, so it is read only |
| `Storage`            | Settings could not be read or written                         |
| `Platform`           | A Windows call failed                                         |

The UI maps `kind` to a message in `i18n/he.ts`. Rust never produces user-facing text.

---

## Storage

- Path: the Tauri app config directory, `settings.json`.
- Writes are atomic: write to `settings.json.tmp`, then rename.
- A missing file yields default settings.
- A file that cannot be parsed is renamed to `settings.corrupt-<timestamp>.json`, and defaults are used. The UI is told.
- Every format change bumps `Settings::version` and adds a migration from the previous version: one pure function per step in `storage::migration`, applied to the JSON before it becomes `Settings`. A file without `version` is version 1.
- A file whose `version` is higher than `Settings::CURRENT_VERSION` is loaded read only: every save is refused with `NewerSettings`, and the UI is told.
- A shortcut whose action type is unknown is loaded as `Action::Unsupported` and written back exactly as it was. See [decision 0007](decisions/0007-settings-versions-and-unknown-shortcuts.md).

---

## Launch modes

| Mode        | Trigger                                      | Behaviour                                                                  |
| ----------- | -------------------------------------------- | -------------------------------------------------------------------------- |
| `Manual`    | Started by the user                          | Open the main window, with the welcome screen until `onboarding_completed` |
| `Autostart` | Started with Windows, argument `--autostart` | Tray only, never the welcome screen                                        |

`LaunchMode::shows_welcome` decides whether the welcome screen opens, and is tested on its own.

Closing the window hides it. The app exits only from the tray menu.
A second instance focuses the first one's window and exits.

---

## Testing

| Layer      | How                                                                                                                             |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `domain`   | Unit tests, no fakes needed                                                                                                     |
| `services` | Unit tests with fake ports                                                                                                      |
| `storage`  | Tests against a temporary directory                                                                                             |
| `platform` | Manual test checklist per stage                                                                                                 |
| UI         | Vitest with happy-dom and Testing Library: helpers, and components rendered and clicked as a user would, with `bindings` mocked |

`npm run check` runs type checking, lint, formatting checks, Clippy and all tests. It passes before every commit.

CI runs the same checks as three parallel jobs:

- **Frontend,** on Linux: type checking, ESLint, Prettier, Vitest, and `npm audit` for high-severity issues in runtime packages.
- **Rust,** on Windows: rustfmt, Clippy and `cargo test`.
- **Dependency audit:** `cargo-deny` with `src-tauri/deny.toml`. Known vulnerabilities and unapproved licenses fail it; duplicate crate versions only warn.

Dependabot gathers minor and patch updates into one weekly PR per ecosystem. A major update gets its own PR.

---

## Build and packaging

- **The version lives in `package.json`.** `tauri.conf.json` reads it from there, and `Cargo.toml` keeps its own copy because Cargo requires one. A test in `src-tauri/tests/version.rs` fails when the two differ.
- **The core is built once,** as an `rlib` that `main.rs` links.
- **The installer is NSIS only,** installed per user (`installMode: "currentUser"`), with Hebrew and English.
- **The content security policy** allows only Klid's own files, plus `data:` images. Styles come from the bundled CSS file, so the production policy has no `'unsafe-inline'`. Only `devCsp` keeps it, because the Vite dev server injects CSS as `<style>` elements.

---

## Decisions and commits

- Every significant decision is a short record in `docs/decisions/NNNN-title.md`: context, decision, consequences.
- Commits follow Conventional Commits: `feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`.
- The commit body explains why, when the reason is not obvious from the change.
