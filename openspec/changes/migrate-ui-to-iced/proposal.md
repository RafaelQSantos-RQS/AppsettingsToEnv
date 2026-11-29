# Proposal

## Why

The UI is written in Slint, which requires a separate `.slint` language and a build-time compiler (`slint-build`). The project owner wants the UI expressed in Rust with iced, keeping the whole application in one language and removing the code-generation step.

## What Changes

- Replace the Slint UI with iced 0.14 widgets and application state
- Remove `slint` and `slint-build` dependencies, delete `build.rs` and `ui/main.slint`
- Preserve all existing behavior: two-pane layout, real-time conversion, fixed 1280x800 window, theme toggle, about popup, clipboard copy, JSON upload, `.env` save, GitHub/LinkedIn links
- **BREAKING** (build only): no Slint compiler step; dependency graph changes from Slint to iced

## Capabilities

No spec-level behavior changes. This is a pure implementation refactor, so `.openspec.yaml` sets `skip_specs: true`. Existing specs under `openspec/specs/` remain the contract and must keep passing.

## Impact

- `Cargo.toml` / `Cargo.lock`: dependencies
- `build.rs`, `ui/main.slint`: deleted
- `src/main.rs`: UI state, messages, update/view, integrations
- `README.md`, `CONTRIBUTING.md`, `openspec/config.yaml`: stack and prerequisites
- CI and packaging: expected unchanged; revisit only if the renderer requires extra runtime libraries
