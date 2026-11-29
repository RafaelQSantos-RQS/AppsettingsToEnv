# Proposal

## Why

`src/main.rs` grew past 900 lines mixing pure conversion logic, view code, styles, icons and the application entry point. That makes every change harder to review and contradicts the Rust skill's guidance to split long files by responsibility.

## What Changes

- Move conversion logic and its tests to `src/conversion.rs`
- Move palette tokens and style functions to `src/theme.rs`
- Move embedded SVG bytes to `src/icons.rs`
- Move `App`, `Message`, update/view and integrations to `src/ui.rs`
- Leave only module declarations and `main()` in `src/main.rs`

## Capabilities

No spec-level behavior changes — this is a file-level refactor. `.openspec.yaml` sets `skip_specs: true`. All 21 tests still pass, unchanged in behavior.

## Impact

- `src/main.rs`, new `src/conversion.rs`, `src/theme.rs`, `src/icons.rs`, `src/ui.rs`
- Packaging and CI unchanged (still one binary)
