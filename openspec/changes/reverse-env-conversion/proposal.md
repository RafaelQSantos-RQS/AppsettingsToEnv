# Proposal

## Why

Users often have a `.env` file from Docker and need to reconstruct an `appsettings.json`. The app currently converts only JSON to ENV. The owner approved adding the reverse direction with explicit policies for the lossy parts.

## What Changes

- Auto-detect direction: input starting with `{` or `[` is JSON, otherwise ENV
- Convert `KEY=value` lines back into nested JSON objects, with contiguous numeric keys becoming arrays
- Infer `true`/`false` and numbers; keep everything else as strings
- Keep `\n`/`\r`/`\t` sequences as literal text (do not unescape)
- Accept blank lines, `#` comments, `export ` prefixes and matching surrounding quotes
- Switch pane titles, placeholders and save filename with the direction; use one "Load file" dialog accepting JSON and ENV
- **BREAKING** (behavior only): input that looks like ENV is now converted instead of showing a JSON parse error

## Capabilities

### New Capabilities

_(none)_

### Modified Capabilities

- `conversion/core`: reverse conversion, type inference and malformed-line errors
- `ui/app`: direction-dependent labels and auto-detection
- `integration/file-io`: one upload dialog for both formats; direction-dependent save filter and filename

## Impact

- `src/main.rs`: reverse parser, direction state, labels, file dialogs, tests
- `README.md`, `packaging/description.txt`
