# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-07-24

### Added

- Initial public release
- Background clipboard daemon with X11 XFixes event monitoring
- Wayland clipboard monitoring via `wl-paste --watch`
- GTK4/libadwaita popup UI with single-instance enforcement
- Super+V shortcut support (manual configuration required)
- SQLite storage with metadata and filesystem cache for blobs
- Text, HTML, image, file URI, audio, and video clipboard support
- Image preview/thumbnail generation
- Searchable clipboard history
- Pin/unpin entries (pinned entries survive reboot)
- Delete and clear history actions
- D-Bus IPC service (`com.hotklip.Daemon`)
- Autostart via desktop entry
- Debian package (`.deb`) with strict permission validation
- Crash reporting with backtrace to `~/.local/share/hotklip/logs/crash.log`
- Diagnostic command: `hotklip --diagnose`
- Safe mode: `hotklip-daemon --safe-mode`
- No-clipboard mode: `hotklip-daemon --no-clipboard`
- Desktop safety: no gsettings/dconf modifications, no Cinnamon extension installation

### Fixed

- N/A (initial release)

### Changed

- N/A (initial release)

### Deprecated

- N/A (initial release)

### Removed

- N/A (initial release)

### Security

- N/A (initial release)