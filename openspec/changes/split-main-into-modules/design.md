# Design

## Context

`src/main.rs` held every concern: flatten/unflatten, direction detection, design tokens, widget styles, embedded icons, state, messages, view and file dialogs. See `proposal.md` for motivation.

## Module boundaries

- `conversion.rs`: pure functions and state types (`flatten`, `convert`, `unflatten_env`, `Direction`, `Conversion`, `normalize_file`) plus 20 unit tests. Depends only on `serde_json`.
- `theme.rs`: Linear palette constants, spacing/font tokens and style closures. Depends only on `iced`.
- `icons.rs`: `include_bytes!` constants. No dependencies.
- `ui.rs`: `Status`, `App`, `Message`, `update`, `view`, file dialogs, icon buttons, 1 state test. Depends on the three modules above plus `iced`.
- `main.rs`: module declarations, window settings and `iced::application` wiring.

Items crossing module boundaries are `pub(crate)`; the binary crate stays a single target.

## Decisions

No `src/lib.rs`: the project ships one binary and has no integration tests that need a library target. No behavior, copy, string or style changes — only moves.

## Risks / Trade-offs

- More files to navigate → each file has one responsibility and is under 450 lines.
- `pub(crate)` visibility is slightly wider than before → still private to the binary.

## Migration Plan

1. Create the four modules
2. Reduce `main.rs` to the entry point
3. fmt, clippy, tests, `openspec validate`, run the app

Rollback: `git revert` the change commit.
