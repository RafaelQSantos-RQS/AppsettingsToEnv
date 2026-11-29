# Tasks

## 1. Implementation

- [x] 1.1 Move conversion logic and 20 tests to `src/conversion.rs`
- [x] 1.2 Move palette tokens and styles to `src/theme.rs`
- [x] 1.3 Move embedded SVG bytes to `src/icons.rs`
- [x] 1.4 Move state, messages, view and integrations to `src/ui.rs`
- [x] 1.5 Reduce `src/main.rs` to module declarations, window settings and `main()`

## 2. Verification

- [x] 2.1 `cargo fmt --check`, clippy, 21/21 tests
- [ ] 2.2 `openspec validate split-main-into-modules` and run the app (startup verified; interactive pass pending)
