# Klid

A lightweight Windows system-tray utility for people who type in Hebrew and English.

> **Status:** early development. The project scaffold is ready, and the features below are planned.

## Features

- **Text snippets:** paste saved text anywhere with a global hotkey.
- **Layout fixer:** convert text typed in the wrong keyboard layout (`akuo` → `שלום`, and back).
- **Password vault** _(planned):_ an encrypted, local-only store for secrets.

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
- [Node.js](https://nodejs.org) 20 or newer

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

## Development

| Command                | What it does                                      |
| ---------------------- | ------------------------------------------------- |
| `npm run check`        | Runs every check below: use it before each commit |
| `npm run typecheck`    | TypeScript type check                             |
| `npm run lint`         | ESLint (UI)                                       |
| `npm run lint:rust`    | Clippy (Rust), warnings treated as errors         |
| `npm run format`       | Formats all code (Prettier + rustfmt)             |
| `npm run format:check` | Verifies formatting without changing files        |
| `npm run test:rust`    | Rust unit tests                                   |

## Project structure

```
klid/
├── src/                  # UI (React + TypeScript)
├── src-tauri/
│   ├── src/              # Rust core
│   ├── capabilities/     # Permissions granted to the UI
│   └── tauri.conf.json   # App configuration
└── docs/                 # Project documentation
```
