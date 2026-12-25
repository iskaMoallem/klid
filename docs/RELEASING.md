# Releasing a version

The steps for publishing a new version of Klid. Pushing the tag, and any other change on GitHub, is done only with the owner's approval.

## 1. Pick the version

Follow [Semantic Versioning](https://semver.org/): a fix raises the last number, a new feature the middle one, and a change that breaks existing settings or habits the first one.

## 2. Update the version

The version is written in two places, and they must match:

- `package.json`
- `src-tauri/Cargo.toml`, then run `cargo check --manifest-path src-tauri/Cargo.toml` so `Cargo.lock` is updated too.

`src-tauri/tauri.conf.json` reads the version from `package.json`, and a test in `src-tauri/tests/version.rs` fails if the two places disagree.

## 3. Update the changelog

In `CHANGELOG.md`, rename `[Unreleased]` to the new version with today's date (`## [1.2.0] - 2027-03-01`), and add a new, empty `[Unreleased]` section above it. The entries are written for users, not developers.

## 4. Check

```powershell
npm run check
```

## 5. Build

```powershell
npm run tauri build
```

The installer is created in `src-tauri/target/release/bundle/`.

## 6. Install and check by hand

On a computer, or a user account, where Klid is not installed:

- [ ] The installer runs, and Klid appears in the tray.
- [ ] The About page shows the new version.
- [ ] A text shortcut pastes in Notepad, and the clipboard is restored afterwards.
- [ ] Fixing the layout converts selected text in Notepad.
- [ ] Shortcuts are still there after quitting Klid and opening it again.
- [ ] "Start with Windows" adds and removes Klid in Task Manager, under Startup apps.
- [ ] Uninstalling removes Klid from the tray and from the list of installed apps.

## 7. Tag

Commit the version and changelog changes through a pull request. Once it is merged, tag the merge commit and push the tag:

```powershell
git tag -a v1.2.0 -m "Klid 1.2.0"
git push origin v1.2.0
```
