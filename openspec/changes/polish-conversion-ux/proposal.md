# Proposal

## Why

The parser error is currently rendered as if it were converted output, so Copy and Save can put the error text on the clipboard or in a `.env` file. Status messages linger, stale success messages survive edits, copy fails silently on empty output, the clipboard failure is cached forever, and the six equally styled icon buttons give the user no primary action. The touch targets are 28px with 4px gaps, below the spacing minimum. JSON files with a UTF-8 BOM are rejected.

## What Changes

- Keep conversion results and parser errors in separate states; render errors next to the input, never in the output pane
- Copy and Save only operate on a valid, non-empty result; retry clipboard initialization after a failure
- Show one status line at the bottom with an icon and a kind, cleared when the input changes
- Give Copy one visually distinct primary action; keep other actions secondary; show a visible label on every button; group each pane's controls inside its region with ≥8px spacing
- Strip a UTF-8 BOM and surrounding whitespace when loading a JSON file
- Model conversion with a type-state enum so invalid output cannot be copied or saved
- **BREAKING** (behavior only): parser error moves from the output pane to the input pane

## Capabilities

### New Capabilities

_(none)_

### Modified Capabilities

- `conversion/core`: invalid JSON is reported as an actionable message near the input and the output stays clean
- `ui/app`: status feedback, primary action hierarchy, control grouping and spacing
- `integration/file-io`: tolerant file input (BOM and surrounding whitespace)

## Impact

- `src/main.rs`: state, update/view, styles, tests
- `.github/workflows/ci.yml`: stricter clippy invocation
- Specs via change deltas
