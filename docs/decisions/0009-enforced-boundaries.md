# 0009. Layer and feature boundaries are enforced by tools

**Status:** Accepted

## Context

[Decision 0002](0002-layered-architecture.md) and ARCHITECTURE.md describe which Rust layer may know which, and the UI has a similar rule between `components`, `features` and `app`. Nothing checked them, so a single convenient import could break a boundary without anyone noticing in review.

## Decision

- **Rust:** `src-tauri/tests/layers.rs` parses every file of a layer with `syn` and fails when a `use` or a path reaches a forbidden layer or crate, following the table in ARCHITECTURE.md. Parsing, rather than searching the text, also catches grouped imports such as `use crate::{domain, platform}` and ignores strings.
- **UI:** ESLint's `no-restricted-imports` stops `components/` from importing `features/` or `app/`, and stops a feature from importing another feature's files. A feature shares through its `index.ts`. The list of features is read from the folder, so a new feature is covered without changing the config.
- **Accessibility:** `eslint-plugin-jsx-a11y-x` with its recommended rules. It is the eslint-community fork of `eslint-plugin-jsx-a11y`, which does not yet support ESLint 10.

## Later

`domain` could become its own crate in a Cargo workspace. The compiler would then refuse a forbidden import by itself, without a test. That is not worth the extra structure now; the test gives the same protection.

## Consequences

- Breaking a boundary fails `npm run check` and CI, with a message that names the file and the import.
- A path that goes through `super::` from one layer into another is not caught. Klid's code reaches other layers only through `crate::`, so this gap is accepted.
