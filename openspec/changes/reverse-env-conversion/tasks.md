# Tasks

## 1. Specs

- [x] 1.1 Write `conversion/core`, `ui/app` and `integration/file-io` deltas

## 2. Implementation

- [x] 2.1 Add pure reverse parser (line parsing, nested keys, arrays, type inference)
- [x] 2.2 Add direction detection and extend `Conversion`/`App`
- [x] 2.3 Switch pane titles/placeholders/save filename with direction; use one "Load file" dialog for both formats
- [x] 2.4 Add reverse tests and direction-detection tests

## 3. Docs

- [x] 3.1 Update `README.md` and `packaging/description.txt`

## 4. Verification

- [x] 4.1 `cargo fmt --check`, clippy, `cargo test`
- [x] 4.2 `openspec validate reverse-env-conversion` and `--specs`
- [ ] 4.3 Run the app and check both directions manually (startup verified; interactive pass pending)
