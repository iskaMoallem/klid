# 0001. No comments in code

**Status:** Accepted

## Context

Comments drift out of date as code changes, and nothing checks them. A comment that explains _what_ code does usually signals that the code itself is unclear. Comments that explain _why_ are valuable, but they are hard to find when scattered across files.

## Decision

Source and configuration files contain no comments of any kind. Clarity comes from intent-revealing names, small single-purpose functions, types that make invalid states impossible, and files with one responsibility.

The reasons behind decisions are recorded in `docs/decisions/` and in commit messages. Attributes and compiler directives that are code (`#[derive]`, `#[cfg(test)]`, `#![cfg_attr]`) are not comments and stay.

## Consequences

- Unclear code is refactored, not annotated.
- Tool directives written as comments (`@ts-expect-error`, `/// <reference>`) are replaced by configuration or by fixing the underlying issue.
- Public Rust items have no doc comments, so `missing_errors_doc` and `missing_panics_doc` are allowed in Clippy.
- Reviewers look for the "why" in the decision log and the git history.
