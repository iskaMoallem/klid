# 0002. Layered architecture with ports

**Status:** Accepted

## Context

Klid mixes pure logic (hotkey rules, shortcut management, settings) with Windows APIs, the clipboard, the file system and Tauri. If these are interleaved, the logic can only be tested by running the full app on Windows, and every change risks side effects across the codebase.

## Decision

The Rust core is split into layers: `domain`, `services`, `storage`, `platform`, `commands` and `app`. Dependencies point inward, towards `domain`.

Services depend only on traits defined in `services::ports` (`SettingsStore`, `HotkeyRegistrar`, `TextOutput`). `storage` and `platform` implement those traits. `app` is the only place where concrete implementations are created and connected.

The full rules are in [ARCHITECTURE.md](../ARCHITECTURE.md).

## Consequences

- Domain and service logic is tested without Windows or Tauri, using in-memory fakes.
- Platform code is small and isolated, and it is the only place `unsafe` is allowed.
- Adding a feature can mean touching several layers, a deliberate cost paid for testability and clear boundaries.
