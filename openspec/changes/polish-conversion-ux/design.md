# Design

## Context

After the iced migration and the dark-only change, `App` holds `output: String`, `var_count`, `copy_status` and `upload_status`. `convert` returns the parser error in the same string as a successful result. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:** make invalid output impossible to copy/save, give clear feedback, apply the UX-laws grouping/hierarchy rules.

**Non-Goals:** drag & drop, keyboard shortcuts, auto-dismissing status timers, syntax highlighting, window resize, explicit `WordOrGlyph` wrapping (the `advanced` feature would be needed; iced's default `Word` wrapping is kept).

## Decisions

### Type-state conversion
`Conversion::{Empty, Valid { output, count }, Invalid { error }}` replaces two fields plus a bool-like check. `output()` returns `Some` only for `Valid`, so Copy and Save cannot see an error message. The empty case is explicit because `{}` is valid JSON with zero lines.

**Alternative considered:** `output: String` + `error: Option<String>` — rejected because it leaves the invalid combination representable.

### Error near the input
The parse error is shown under the input editor as `Invalid JSON — <parser message>`, with an info glyph in the danger color. The output pane shows no error text.

### Status line
One `Status { kind, text }` in a bottom bar, with a glyph (`✓` / `⚠`) so the kind is not conveyed by color alone. Exact strings from the spec are unchanged. Status is cleared on edit/load/clear.

### Visual hierarchy and grouping
Copy is the single filled primary button with a visible label; every other button (Save, Clear, Load, About, GitHub, LinkedIn) is secondary with an icon and a visible label. The About popup's Close stays a single X glyph: it is a universal convention and needs no text. Tooltips were removed: iced 0.14 shows them on mouse hover only, so they do not name a control for keyboard users and those near the bottom edge could be clipped. Each pane's title, editor and error form one bordered region (common region); button rows sit outside it with 8px spacing. Buttons are 36px with 8px gaps.

**Alternative considered:** keeping six identical icon buttons with tooltips — rejected by Von Restorff / one-primary-CTA and by "every control has a name".

### Tolerant file input
`pick_json` strips a UTF-8 BOM and trims surrounding whitespace before feeding `set_input`. Output stays strict `KEY=value` (Postel's law).

### Tokens
Spacing, radius, font sizes and semantic colors become named constants in `src/main.rs`. The 3:1 border rule is kept with a solid hairline (currently `#63656b`, 3.08:1 on the surface); the palette values themselves are owned by the `linear-palette` change.

## Risks / Trade-offs

- **Status no longer in the pane footers** → accepted; it is always visible in the bottom bar.
- **Copy button grows** → accepted; space is available at 1280px.
- **Stripping BOM/whitespace** → accepted; the file on disk is untouched.

## Migration Plan

1. Write spec deltas
2. Replace conversion state and update handlers
3. Rework view (error line, status bar, primary CTA, tokens)
4. Update tests and CI lint
5. `cargo fmt --check`, clippy, test, `openspec validate`, run the app

Rollback: `git revert` the change commit.

## Open Questions

None.
