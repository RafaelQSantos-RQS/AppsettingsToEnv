# Design

## Context

`flatten` is lossy: nulls are dropped, numbers/bools/strings collapse to the same text, and escaped newlines are indistinguishable from literal `\n`. See `proposal.md` for motivation.

## Goals / Non-Goals

**Goals:** useful ENV → JSON conversion with documented, predictable policies.

**Non-Goals:** perfect round-trip (impossible without metadata), unescaping control characters, editable direction toggle, `.env` interpolation `${VAR}`, multi-file input.

## Decisions

### Auto-detection
`detect_direction` uses the first non-whitespace character: `{`/`[` → JSON→ENV, anything else → ENV→JSON. Empty input keeps JSON→ENV so the app opens as before. This avoids a new button (Occam's Razor) and preserves the two-pane mental model (Jakob's Law).

### Reverse parser
Split each line on the first `=`, trim the key, strip an optional `export ` prefix and matching surrounding quotes. Blank lines and `#` comments are ignored. A line without `=` is an error naming the line number (actionable feedback). `__` splits the key into path segments; empty segments and paths that collide with a scalar are errors.

### Arrays
After insertion, any object whose keys are exactly `"0".."n-1"` is collapsed into a JSON array. Sparse numeric keys stay an object with string keys — this is deterministic and avoids inventing `null` entries.

### Types
`true`/`false` → bool; integer/float text → number; everything else → string. No unescaping: a literal `\n` in ENV stays the two characters `\n` in JSON, so Windows paths and regexes are not corrupted. The cost is that a real newline written by the forward conversion comes back as literal text.

### Output and count
Pretty-printed JSON with 2-space indentation; count is the number of accepted `KEY=value` lines.

## Risks / Trade-offs

- Round-trip is semantic, not byte-identical → accepted.
- Numbers with leading zeros normalize (`007` → `7`) → accepted.
- A user who types JSON with a leading BOM/whitespace is still detected correctly (`trim_start`).

## Migration Plan

1. Spec deltas
2. Pure reverse parser + tests
3. Direction state and UI/file-dialog wiring
4. Docs
5. fmt, clippy, tests, `openspec validate`, run the app

Rollback: `git revert` the change commit.
