# 0003. Generated TypeScript bindings with a pinned tauri-specta

**Status:** Accepted

## Context

The UI calls Rust commands and receives Rust types. If the TypeScript types and the `invoke` calls are written by hand, every change to a command or a type has to be made twice, and a mismatch is only found at runtime.

`tauri-specta` generates both the types and typed command functions from the Rust code. Its version for Tauri 2 is still a release candidate (`2.0.0-rc.30`, with `specta 2.0.0-rc.29`). The alternative, `ts-rs`, is stable but generates types only, so command names and arguments would still be written by hand.

## Decision

- Use `tauri-specta`, `specta` and `specta-typescript` with exact versions (`=`), so an update never arrives silently.
- `commands::builder` lists every command once. It is used both to handle `invoke` and to export `src/bindings.ts`.
- A debug run of the app writes `src/bindings.ts`. The file is committed, excluded from ESLint and Prettier, and never edited by hand.
- A Rust test exports the bindings to a temporary file and compares them with the committed file, so `npm run check` fails when they are stale.
- Domain and service types derive `specta::Type` next to `serde`. Specta only describes types and has no runtime behaviour, so it belongs with serde rather than in an adapter layer.
- Commands use the default error mode: a failed command rejects its promise with `AppError`, which fits React Query.

## Consequences

- A single source of truth: changing a Rust type or command changes the TypeScript side, and the compiler finds every affected call.
- Upgrading these crates is a deliberate step: bump all three together, regenerate the bindings and run the checks.
- When `tauri-specta` 2 is released as stable, move to it and drop the exact pins.
