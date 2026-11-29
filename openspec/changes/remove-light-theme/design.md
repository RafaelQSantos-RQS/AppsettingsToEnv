# Design

## Context

After the iced migration, the theme is a `dark: bool` in `App` and `theme_for(dark)` builds either palette. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:**
- Keep only the dark palette
- Remove the toggle and all conditional theme code

**Non-Goals:**
- Redesigning the dark palette
- Detecting or following the system theme

## Decisions

### Fixed dark palette
Remove `dark` from `App` and the `bool` parameter from every style helper. A single `theme()` returns `Theme::custom("Obsidian Ink", ...)`.

**Why:** one source of truth, no dead branches. **Alternative considered:** keep the bool hardcoded to `true` — rejected as dead code.

### Delete unused icon assets
`sun.svg`/`moon.svg` and the black GitHub/LinkedIn variants have no remaining references once the light theme is gone.

**Why:** avoid shipping unused assets and ambiguous "which icon for which theme" choices.

## Risks / Trade-offs

- **Users who preferred the light theme lose it** → accepted by the project owner.
- **Dark-only may clash with a light desktop** → accepted; no system-theme detection in this change.

## Migration Plan

1. Simplify state and styles to dark-only
2. Remove the toggle from the header
3. Delete unused icons
4. Update docs and spec
5. `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, run the app

Rollback: `git revert` the change commit restores the toggle and light palette.

## Open Questions

None.
