# Design

## Context

Colors are currently named after the old warm palette (`INK`, `VELVET`, `ALMOND`). See `proposal.md` for motivation. Sources: [designkit.sh](https://designkit.sh/getdesign/linear.app), [Faundr's measurements of linear.app](https://faundr.dev/resources/design-md/linear/DESIGN.md), [webdesignhot tokens](https://www.webdesignhot.com/design.md/linear/).

## Token mapping

| Role | Linear token | Hex | Contrast |
|---|---|---|---|
| Canvas | Night | `#08090a` | — |
| Pane surface | Raised | `#161718` | text 16.9:1 |
| Muted text | Steel | `#8a8f98` | 5.5:1 on surface |
| Border | brightened hairline | `#63656b` | 3.1:1 on surface |
| Hover fill | Secondary surface | `#28282c` | — |
| Primary CTA | Pill | `#e5e5e6` / text `#08090a` | 15.8:1 |
| Pressed CTA | Pill press | `#cfcfd1` | — |
| Success | Linear success | `#4cb782` | 7.2:1 on surface |
| Warning | Linear warning | `#f2c94c` | — |
| Danger | Linear danger | `#eb5757` | 5.2:1 on surface |

Linear's own hairlines are 1.2–1.8:1; the app keeps its 3:1 rule by brightening the hairline to `#63656b`. Indigo `#5e6ad2` is excluded.

## Decisions

Rename the constants to role names (`CANVAS`, `SURFACE`, `TEXT`, `MUTED`, `BORDER`, `CTA`) so the next palette swap touches one block. Keep the type-state, status bar and button hierarchy unchanged.

## Risks / Trade-offs

- Lower chromatic warmth than before → accepted by the owner.
- Brighter borders than real Linear → more visible structure, still accessible.

## Migration Plan

1. Replace the constant block and its usages
2. Update the token note in `polish-conversion-ux/design.md`
3. `cargo fmt`, clippy, tests, run the app

Rollback: `git revert` the change commit.
