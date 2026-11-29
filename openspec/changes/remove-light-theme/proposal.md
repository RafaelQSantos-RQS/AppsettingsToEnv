# Proposal

## Why

The light theme was never wanted; it only exists because it was accepted at the time. Keeping two palettes and a toggle adds UI surface and conditional styling for a theme nobody uses.

## What Changes

- Remove the light theme and the theme toggle button
- The application always uses the dark palette (Obsidian Ink `#151311`, Velvet Curfew `#4B262F`, Almond Hearth `#EED3BA`)
- Remove the sun/moon icons and the light-only GitHub/LinkedIn icon variants
- Update the documentation and the `ui/app` spec (the "Theme toggle" requirement is removed)

## Capabilities

### New Capabilities

_(none)_

### Modified Capabilities

- `ui/app`: the "Theme toggle" requirement is removed; the application uses a fixed dark theme.

## Impact

- `src/main.rs`: state, messages, view and styles
- `ui/icons/`: delete `sun.svg`, `moon.svg`, `GitHub_Invertocat_Black.svg`, `linkedin_black.svg`
- `README.md`, `packaging/description.txt`
- `openspec/specs/ui/app/spec.md` (via change delta)
