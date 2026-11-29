# Tasks

## 1. Specs

- [x] 1.1 Write `conversion/core`, `ui/app` and `integration/file-io` deltas

## 2. Implementation

- [x] 2.1 Replace `output`/`var_count` with `Conversion` type-state; update `set_input` and `update`
- [x] 2.2 Render parser errors under the input; keep the output pane clean
- [x] 2.3 Add bottom status bar with kind + glyph; clear status on input change; fix clipboard retry and empty-output guards
- [x] 2.4 Add primary Copy CTA, secondary Save, labelled modal links, pane grouping and 8px/36px targets
- [x] 2.5 Strip BOM/whitespace on load; add named tokens and contrast fixes

## 3. Code quality

- [x] 3.1 Rename tests to descriptive names, one behavior per test; add invalid-state and BOM tests
- [x] 3.2 Strengthen CI clippy to `--all-targets --all-features --locked`

## 4. Verification

- [x] 4.1 `cargo fmt --check`, clippy, `cargo test`, `cargo audit`
- [x] 4.2 `openspec validate polish-conversion-ux` and `--specs`
- [ ] 4.3 Run the app and check error/copy/save/status visually (startup verified; interactive pass pending)
