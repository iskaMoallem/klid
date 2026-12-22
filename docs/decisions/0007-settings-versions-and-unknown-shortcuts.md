# 0007. Versions for the settings file, and keeping what is not understood

**Status:** Accepted

## Context

`settings.json` holds every shortcut the user has made. Until now, a file that did not parse as `Settings` was treated as corrupt: it was set aside as `settings.corrupt-<timestamp>.json` and Klid started empty. That is right for a damaged file, but it was also what happened when an older Klid met a shortcut type it did not know, for example after running a newer version and then going back. One unknown shortcut cost the user all of them.

Stage 3 also adds preferences (launch at startup, close notification, theme, onboarding), which changes the file's shape, so the format needs a real version and a way to move old files forward.

## Decision

- **The file carries a `version`.** A file without one is version 1. The current version is 2, which moves `hasCompletedOnboarding` and `launchAtLogin` into a `preferences` object.
- **Migrations work on JSON, one pure function per step.** `storage::migration` applies each step in order, from the file's version to the current one, before the JSON becomes `Settings`. Each step writes its own literal defaults, so an old step does not change meaning when later versions change `Preferences::default()`. A test checks that every version before the current one has a step.
- **A file from a newer version is read only.** It is loaded as well as this version can, but `JsonSettingsStore::save` checks the version on disk and refuses with `NewerSettings`. The UI shows a notice from the `StartupReport`. The newer version's data is never overwritten by an older one.
- **An unknown action is kept, not dropped.** On load, `storage::unsupported_actions` replaces an action whose `type` is not a supported type with `{ "type": "unsupported", "original": "<the action's JSON>" }`, which becomes `Action::Unsupported`. On save it puts the original JSON back. The rest of the shortcut (id, name, hotkey, enabled) is read as usual, so the shortcut appears in the list in its place and can be edited or deleted.
- **An unsupported shortcut is never active.** `ShortcutService` refuses to register it and reports `UnsupportedAction` as its registration failure, which the list already shows as the reason. Its `isEnabled` is left as it was, so the file does not change just because an older version read it.
- **Only an unknown action type counts as unsupported.** A known type with missing or wrong fields is still a corrupt file. The list of supported types lives in storage, next to the file format, and a test fails if it does not match `Action`.
- **Shortcuts and preferences share one owner.** `SharedSettings` holds the loaded `Settings` and saves the whole file. `ShortcutService` and `PreferencesService` both change it through `SharedSettings::update`, so a change to one never overwrites the other with a stale copy.

- **Klid starts with Windows only after the welcome screen.** Registration follows `Preferences::starts_with_windows`, which is `launch_at_startup && onboarding_completed`. The choice is made with the "הפעלה עם Windows" switch on the last step of the welcome screen, and takes effect when "סיום" saves `onboarding_completed`. So a start with `--autostart`, which never shows the welcome screen, cannot happen before the user has seen it.

- **Only an installed build touches launching with Windows.** `PluginAutostart` applies `starts_with_windows` on every start and every change. In a development build (`debug_assertions`) it does nothing, because the plugin registers the path of the running executable, and a development build would otherwise register itself to start with Windows. The preference is still saved, so the settings page behaves the same.

## Consequences

- Going back to an older Klid no longer loses shortcuts. Unknown ones are visible, inactive, and preserved byte for byte in normalized JSON.
- Adding an action means also adding its type name to `SUPPORTED_TYPES`.
- Until the welcome screen is finished, `launch_at_startup` is saved but not registered with Windows.
- Launching with Windows cannot be tested with `npm run tauri dev`; it needs a build from `npm run tauri build`.
- Every format change needs a version bump and a migration step, with a test.
- The UI receives the original JSON of an unsupported action as text. It only shows that the shortcut is not supported, and never edits that text.
