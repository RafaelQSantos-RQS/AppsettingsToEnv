# Appsettings To Env

[![CI](https://github.com/RafaelQSantos-RQS/AppsettingsToEnv/actions/workflows/ci.yml/badge.svg)](https://github.com/RafaelQSantos-RQS/AppsettingsToEnv/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Converts `appsettings.json` (.NET configuration) into environment variables in `KEY=value` format, ready for Docker containers.

<!-- TODO: Add screenshots here (normal state, error state) -->

## Installation

### cargo install

```bash
cargo install appsettingstoenv
```

### .deb package

Download the latest `.deb` from [Releases](https://github.com/RafaelQSantos-RQS/AppsettingsToEnv/releases) and install:

```bash
sudo dpkg -i appsettingstoenv_*.deb
```

### AppImage

Download the latest AppImage from [Releases](https://github.com/RafaelQSantos-RQS/AppsettingsToEnv/releases), make it executable, and run:

```bash
chmod +x appsettingstoenv_*.AppImage
./appsettingstoenv_*.AppImage
```

### Flatpak

_(Coming soon — build from the Flatpak manifest in `packaging/`.)_

## Usage

Paste JSON or ENV into the left panel — the direction is detected automatically (`{`/`[` means JSON, anything else means ENV) and the result appears in real time on the right panel. Then copy the result.

- **Load file** — opens one dialog for `.json`, `.env` and `.txt`; the direction follows the content
- **Clear** — empties both panels
- **Copy** — copies the result to the clipboard
- **Save** — saves as `.env`, or as `appsettings.json` in reverse mode

## Conversion rules

Follows the Microsoft convention for configuration via environment variables:

| JSON | Result |
|---|---|
| `"ConnectionStrings": { "Default": "Server=db" }` | `ConnectionStrings__Default=Server=db` |
| `"AllowedHosts": ["a", "b"]` | `AllowedHosts__0=a`<br>`AllowedHosts__1=b` |
| `"Feature": null` | *(omitted)* |

- Nested keys use `__` as separator
- Arrays are indexed (`Key__0`, `Key__1`, ...)
- `null` values are ignored
- Invalid input shows the error next to the input, never as conversion output
- Line breaks and tabs in values are escaped (`\n`, `\r`, `\t`) to keep one entry per line

In reverse mode, `__` rebuilds nested objects, contiguous indices rebuild arrays, `true`/`false` and numbers are inferred, other values stay strings, and escape sequences remain literal text. Blank lines, `#` comments, `export ` prefixes and matching quotes are accepted.

## Build from source

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)
- System libraries for iced: `libx11-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libgl-dev`, `libfontconfig1-dev`
- `pkg-config` (for build scripts)

On Debian/Ubuntu:

```bash
sudo apt install pkg-config libx11-dev libxkbcommon-dev libwayland-dev libgl-dev libfontconfig1-dev
```

### Build and run

```bash
cargo run
```

## Tests

```bash
cargo test
```

## Stack

- **Rust** with [iced](https://iced.rs) (desktop UI)
- **serde_json** (parse), **arboard** (clipboard), **rfd** (file picker)

## Troubleshooting

**Build fails with "cannot find -lX11"**

Install the X11 development library:

```bash
sudo apt install libx11-dev
```

**Clipboard doesn't work on Wayland**

arboard requires the `wl-clipboard` tool on Wayland:

```bash
sudo apt install wl-clipboard
```
