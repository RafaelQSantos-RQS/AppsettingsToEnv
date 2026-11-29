# Proposal

## Why

The Obsidian Ink / Velvet Curfew / Almond Hearth palette no longer fits the owner's taste. Replace it with the dark palette measured from Linear, a real dark-native developer tool, instead of a generic generated scheme.

## What Changes

- Map Linear's graphite surface ladder and near-white text onto the app's semantic tokens
- Keep the inverse near-white Copy CTA, already the app's single primary action
- Keep a 3:1 border by using a brighter hairline than Linear's original low-contrast hairline
- Keep status semantic colors from Linear (green success, red danger, yellow warning)
- Leave the Linear indigo out: it is violet-leaning and the design skill bans violet in the product's own palette

## Capabilities

No spec-level behavior changes — colors are not a contract in `openspec/specs/`. `.openspec.yaml` sets `skip_specs: true`.

## Impact

- `src/main.rs`: color constants and the styles that use them
- `openspec/changes/polish-conversion-ux/design.md`: token/contrast note
