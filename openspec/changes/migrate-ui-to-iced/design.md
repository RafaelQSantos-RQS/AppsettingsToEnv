# Design

## Context

The UI lives in `ui/main.slint` and is compiled by `build.rs` into Rust types. All behavior handlers (conversion, clipboard, file dialogs, links) live in `src/main.rs`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Express the same UI in Rust with iced 0.14
- Keep the existing conversion logic and tests untouched
- Keep clipboard and file-dialog error messages identical to the current implementation

**Non-Goals:**
- New features, layout changes, or resizable window
- Pixel-perfect parity with the Slint `fluent` style
- Full accessibility parity (`accessible-label` has no direct iced 0.14 equivalent)

## Decisions

### iced 0.14 with the `svg` feature
`iced` is added with `features = ["svg"]` (not default) to render the existing icons. Default features bring `wgpu`, `tiny-skia`, `x11` and `wayland`.

**Alternative considered:** keeping Slint (rejected by the requirement) and egui (immediate-mode, less aligned with the current state-driven structure).

### Keep `arboard` for clipboard
The specs require `"No clipboard: <error>"` and `"Copy failed: <error>"`. `iced::clipboard::write` returns a `Task` without an error, so switching would lose those messages.

**Alternative considered:** `iced::clipboard`, rejected to preserve spec behavior.

### File dialogs via `Task::perform`
`rfd` blocks its thread. `Task::perform` runs the blocking work off the UI thread and delivers a message, replacing the manual `std::thread::spawn` + `invoke_from_event_loop` pairs. Cancellation is represented as `None` so the current "do nothing" behavior is preserved.

### Custom palette instead of built-in themes
`Theme::custom` with the existing colors (Obsidian Ink `#151311`, Velvet Curfew `#4B262F`, Almond Hearth `#EED3BA`) keeps the visual identity. Container/button/text styles derive from the same `dark` flag.

### Modal via `stack!` + `mouse_area`
iced 0.14 has no `widget::modal`. The official `examples/modal` pattern (`stack!`, `opaque`, `mouse_area`, `center`) provides click-outside-to-close without adding `iced_aw`.

### Icons embedded with `include_bytes!`
SVG handles are built from bytes compiled into the binary, so packaging (`.deb`, AppImage) does not depend on runtime asset paths. Stroke icons are tinted through `svg::Style { color }`; the GitHub/LinkedIn pairs keep their existing black/white variants.

### Fixed window and application id
`window::Settings { size: 1280x800, resizable: false, platform_specific.application_id: "appsettingstoenv" }` replaces the Slint fixed-size properties and `set_xdg_app_id`.

## Risks / Trade-offs

- **wgpu/Vulkan availability** → iced's default renderer falls back to `tiny-skia`; if a target machine still fails, build with `default-features = false` and only `svg`, `tiny-skia`, `x11`, `wayland`, `thread-pool`.
- **Visual differences** → accepted; colors, spacing and monospace font are preserved, native widget rendering is not.
- **Accessibility labels** → replaced by tooltips; accepted for this refactor.
- **`src/main.rs` growth** → the UI moves from `.slint` into Rust; keep one file until it approaches ~500 lines, then split.

## Migration Plan

1. `cargo add iced@0.14.0 --features svg`; `cargo remove slint slint-build`
2. Delete `build.rs` and `ui/main.slint`
3. Rewrite `src/main.rs` (state, messages, update, view, integrations)
4. Update docs and `openspec/config.yaml`
5. `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, manual smoke test

Rollback: `git revert` the change commit restores the Slint implementation.

## Open Questions

None.
