<div align="center">

<img src="data/icons/hotklip.svg" alt="HotKlip" width="96"/>

# HotKlip 🔥📋

**A native Linux clipboard history manager — Win+V for Linux.**

HotKlip replicates the Windows Clipboard History experience as a seamless, native desktop feature on Linux Mint, Ubuntu, and Debian.

[Linux Mint](#) • [Ubuntu](#) • [Debian](#)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GTK4](https://img.shields.io/badge/GTK4-%2357a764.svg?style=flat&logo=gtk&logoColor=white)](https://gtk.org/)
[![D-Bus](https://img.shields.io/badge/D--Bus-%2368a723.svg?style=flat)]()
[![Debian Package](https://img.shields.io/badge/Debian-%23A80030.svg?style=flat&logo=debian&logoColor=white)](https://www.debian.org/)

</div>

## ✨ Features

- 🔄 **Background clipboard daemon** — monitors clipboard changes automatically
- 🔍 **Searchable history** — find any past clipboard entry instantly
- 📌 **Pin important items** — pinned entries persist across reboots
- 🖼️ **Image support** — captures and previews common copied images
- 📄 **Text and URI support** — stores plain text, HTML-like text, and file URIs
- ⌨️ **Super+V shortcut** — opens instantly, just like Windows
- 🎨 **Native GTK4/Adwaita UI** — matches your desktop theme
- 🗑️ **Auto-cleanup** — non-pinned entries cleared on reboot
- 🔒 **Private** — fully local, no network, no telemetry

## Quick Start

### Prerequisites

```bash
# Debian/Ubuntu/Mint
sudo apt install libgtk-4-dev libadwaita-1-dev libsqlite3-dev \
    libx11-dev libxcb1-dev libxcb-keysyms1-dev libxcb-xfixes0-dev \
    libdbus-1-dev pkg-config build-essential xclip xdotool wl-clipboard

# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build

```bash
cargo build --release
```

### Install

```bash
./scripts/install.sh
```

This will:
1. Install binaries to `/opt/hotklip/`
2. Add a desktop launcher
3. Set up autostart for the daemon

> **Note:** HotKlip does NOT modify desktop keyboard shortcuts. To use Super+V:
> 1. Open your desktop environment's keyboard settings
> 2. Add a custom shortcut:
>    - **Name:** HotKlip Clipboard
>    - **Command:** `/opt/hotklip/hotklip --show`
>    - **Shortcut:** Super+V

### Run

```bash
# Start the daemon (or reboot — it autostarts)
hotklip-daemon &

# Open the popup
hotklip --show
# Or press Super+V (if you configured the keyboard shortcut manually)

# Diagnostics and recovery
hotklip --diagnose
hotklip-daemon --safe-mode
hotklip --reset-config
hotklip --purge-data
```

## Architecture

```
┌─────────────────────┐     D-Bus      ┌───────────────────┐
│   hotklip-daemon    │◄───────────────►│    hotklip (UI)   │
│                     │                 │                   │
│  • Clipboard watch  │                 │  • GTK4/Adwaita   │
│  • XFixes events    │                 │  • Search/filter  │
│  • SQLite storage   │                 │  • Pin/delete     │
│  • Blob caching     │                 │  • Paste action   │
└──────────┬──────────┘                 └───────────────────┘
           │
    ~/.local/share/hotklip/
    ├── clipboard.db
    └── cache/
        ├── images/
        ├── videos/
        ├── audio/
        └── previews/
```

| Component | Purpose |
|-----------|---------|
| `hotklip-daemon` | Background service that monitors clipboard via XFixes (X11) or wl-paste (Wayland) |
| `hotklip` | GTK4 popup UI, single-instance, opens via `hotklip --show` |
| `hotklip-common` | Shared types, paths, constants |

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Super+V` | Open/close clipboard history (requires manual shortcut setup in DE settings) |
| `↑/↓` | Navigate entries |
| `Enter` | Paste selected entry |
| `Escape` | Close popup |
| `Ctrl+F` | Focus search |

## Supported Content Types

| Type | MIME Examples | Storage |
|------|-------------|---------|
| Text | `text/plain` | Inline in SQLite |
| HTML | `text/html` | Inline in SQLite |
| Images | `image/png`, `image/jpeg`, `image/gif` | Cached as files |
| Files | `text/uri-list` | Inline paths |
| Audio/video | Not currently captured | Planned expansion |

## Uninstall

```bash
./scripts/uninstall.sh

# Remove user data explicitly, if desired
./scripts/uninstall.sh --purge
```

## Wayland Limitations

On Wayland, clipboard access by background processes is restricted:

- **X11 (default on Linux Mint Cinnamon)**: Full functionality via XFixes events
- **Wayland**: Uses `wl-paste --watch` for clipboard monitoring (requires `wl-clipboard`); availability depends on compositor policy
- **Paste helpers**: Text/image restoration requires `xclip` on X11 or `wl-copy` on Wayland. Missing helpers are reported in `ui.log` instead of crashing the UI.
- **Global shortcuts on Wayland**: Must be configured through your DE's keyboard settings.
- **Super+V shortcut**: HotKlip does NOT modify desktop settings. You must add a custom keyboard shortcut manually:
  **Name:** HotKlip Clipboard, **Command:** `/opt/hotklip/hotklip --show`, **Shortcut:** Super+V
- **Safe mode**: `hotklip-daemon --safe-mode` starts logging and D-Bus diagnostics without opening the persistent clipboard database or monitoring the clipboard.
- **Logs**: Runtime logs are stored under `~/.local/share/hotklip/logs/`.

## Tested On

- ✅ Linux Mint 22.x (Cinnamon/X11)
- ✅ Ubuntu 24.04+ (GNOME)
- ✅ Debian stable

## License

MIT
