# Tasks

## 1. Dependencies and cleanup

- [x] 1.1 Add iced via cargo CLI: `cargo add iced@0.14.0 --features svg`
- [x] 1.2 Remove Slint via cargo CLI: `cargo remove slint` and `cargo remove slint-build --build`
- [x] 1.3 Delete `build.rs` and `ui/main.slint`; keep `ui/icons/`

## 2. Implementation

- [x] 2.1 Add `App` state, `Message` enum, `set_input` helper and `update` handlers
- [x] 2.2 Build the two-pane `view` with custom palette, monospace editors and icon buttons
- [x] 2.3 Wire clipboard (arboard), upload/save (`Task::perform` + `rfd`) and external links
- [x] 2.4 Configure window (1280x800, non-resizable, application id) and theme selection
- [x] 2.5 Implement the About popup with click-outside-to-close

## 3. Documentation

- [x] 3.1 Update `README.md` (stack, prerequisites, troubleshooting)
- [x] 3.2 Update `CONTRIBUTING.md` and `openspec/config.yaml`

## 4. Verification

- [x] 4.1 `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo audit`
- [ ] 4.2 Smoke test: paste JSON, upload, copy, save, clear, theme toggle, About open/close, links, window size (startup verified; interactive pass pending)
