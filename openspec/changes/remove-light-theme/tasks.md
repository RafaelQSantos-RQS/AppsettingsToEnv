# Tasks

## 1. Implementation

- [x] 1.1 Remove `dark` from `App`, drop `ToggleTheme`, and make `theme()` always return the dark palette
- [x] 1.2 Remove the theme toggle button and simplify style helpers to dark-only
- [x] 1.3 Delete `sun.svg`, `moon.svg`, `GitHub_Invertocat_Black.svg` and `linkedin_black.svg`

## 2. Documentation and spec

- [x] 2.1 Remove the theme toggle from `README.md` and the theme mention from `packaging/description.txt`
- [x] 2.2 Write the `ui/app` spec delta removing the "Theme toggle" requirement

## 3. Verification

- [x] 3.1 `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo audit`
- [x] 3.2 Run the app and confirm it opens directly in the dark theme with no toggle
