# Klid

[![Check](https://github.com/iskaMoallem/klid/actions/workflows/check.yml/badge.svg)](https://github.com/iskaMoallem/klid/actions/workflows/check.yml)

A lightweight Windows system-tray utility for people who type in Hebrew and English.

> **Status:** early development. Text snippets and the layout fixer work end to end.

## Features

- **Text snippets:** paste saved text anywhere with a global hotkey. Shortcuts are managed from a Hebrew, right-to-left screen with a hotkey recorder, and run from the system tray.
- **Layout fixer:** select text typed in the wrong keyboard layout and press a hotkey to convert it (`akuo` → `שלום`, and back).
- **Password vault** _(planned):_ an encrypted, local-only store for secrets.

### What works today

- Add, edit, enable, disable and delete shortcuts that paste text in any program.
- The clipboard is restored after each paste, and pasted text is kept out of Windows clipboard history.
- Hotkeys taken by another program, used twice, or reserved for editing (`Ctrl+C`, `Alt+F4`, …) are refused with a clear message.
- Fix text typed in the wrong layout, Hebrew ↔ English. The character map is read from the keyboard layouts installed in Windows, and the keyboard can switch to the corrected language as well.
- Runs from the tray, starts with Windows on request, and keeps a single instance.

## Principles

- **Private by default.** Hotkeys use `RegisterHotKey`. Keystrokes are never logged.
- **Local only.** No network access, no telemetry.
- **Secrets stay in Rust.** Encryption keys never reach the UI layer.
- **No home-made crypto.** Only well-reviewed crates (`argon2`, `chacha20poly1305`, `zeroize`).

## Tech stack

| Layer | Technology                            |
| ----- | ------------------------------------- |
| Shell | [Tauri 2](https://tauri.app)          |
| Core  | Rust (`src-tauri/`)                   |
| UI    | React 19 + TypeScript + Vite (`src/`) |

## Getting started

### Prerequisites

- Windows 10/11
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (Desktop development with C++)
- [Rust](https://www.rust-lang.org/tools/install) (stable, MSVC toolchain)
- [Node.js](https://nodejs.org) 26 or newer (see `.nvmrc`)

For a step-by-step setup guide, see [docs/SETUP.md](docs/SETUP.md).

### Run

```powershell
npm install
npm run tauri dev
```

### Build an installer

```powershell
npm run tauri build
```

This creates one NSIS installer in `src-tauri/target/release/bundle/nsis/`. It installs for the current user, without administrator rights, in Hebrew or English.

## Development

| Command                | What it does                                      |
| ---------------------- | ------------------------------------------------- |
| `npm run check`        | Runs every check below: use it before each commit |
| `npm run typecheck`    | TypeScript type check                             |
| `npm run lint`         | ESLint (UI)                                       |
| `npm run lint:rust`    | Clippy (Rust), warnings treated as errors         |
| `npm run format`       | Formats all code (Prettier + rustfmt)             |
| `npm run format:check` | Verifies formatting without changing files        |
| `npm run test`         | UI unit tests (Vitest)                            |
| `npm run test:rust`    | Rust unit tests                                   |

## Project structure

```
klid/
├── src/                  # UI (React + TypeScript); bindings.ts is generated
├── src-tauri/
│   ├── src/              # Rust core
│   ├── capabilities/     # Permissions granted to the UI
│   └── tauri.conf.json   # App configuration
└── docs/                 # Architecture, decisions and setup
```

## Contributing

1. Create a branch for each change: `feat/<name>`, `fix/<name>` or `docs/<name>`.
2. Run `npm run check` before every commit.
3. Write commit messages in [Conventional Commits](https://www.conventionalcommits.org) style (`feat:`, `fix:`, `docs:`, `chore:`…).
4. Open a pull request. It is merged only after CI passes and the change is reviewed.

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) first: it defines the layers and code rules, and [docs/decisions/](docs/decisions/) explains why.

Report security problems privately, as described in [SECURITY.md](SECURITY.md). Changes between versions are listed in [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE)
