# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in HotKlip, please report it privately via email.

**Email:** security@hotklip.dev  
**PGP Key:** [Available on request]

Please do NOT open public issues for security vulnerabilities.

### What to Include

1. Description of the vulnerability
2. Steps to reproduce
3. Potential impact
4. Suggested fix (if available)

### Response Timeline

- **Within 48 hours:** Acknowledgment of your report
- **Within 7 days:** Initial assessment and remediation plan
- **Within 30 days:** Fix released with security advisory

## Security Principles

### Local-Only Architecture

HotKlip operates entirely locally:

- No network communication
- No telemetry
- No remote services
- No account requirements

All clipboard data stays on the user's machine.

### Desktop Safety

HotKlip follows a strict desktop safety policy:

- **No gsettings/dconf modifications**
- **No Cinnamon keybinding registration**
- **No XGrabKey or global keyboard hooks**
- **No Cinnamon extensions/applets**
- Manual shortcut setup only

This prevents desktop corruption and maintains system stability.

### Clipboard Data Handling

- Clipboard data is stored in `~/.local/share/hotklip/`
- SQLite database for metadata
- Large blobs stored as files in cache directories
- User controls data lifetime via pin/unpin
- Temporary entries cleared on reboot/login

### Process Isolation

- Daemon runs as user process (not system service)
- D-Bus communication on session bus only
- UI runs as separate process
- No elevated privileges

### Input Validation

- All D-Bus method parameters validated
- Clipboard content sanitized
- File paths validated before operations
- SQL injection prevented via parameterized queries

## Supported Versions

| Version | Supported          |
|---------|-------------------|
| 1.x     | Yes               |
| < 1.0   | No                |

## Security Updates

Security updates are released as patch versions (e.g., 1.0.1) and announced via:

- GitHub Security Advisories
- CHANGELOG.md `[Security]` section
- Repository release notes

## Known Limitations

### Wayland Clipboard Access

Wayland restricts background clipboard access for security. HotKlip uses `wl-paste --watch` as the best-effort fallback. Full functionality requires X11 or compositor-specific integration.

### Autostart

Desktop entries in `~/.config/autostart/` and `/etc/xdg/autostart/` are trusted by the desktop environment. Users should verify the package signature before installation.

## Dependencies

HotKlip depends on system libraries. Security updates to these libraries are handled by the distribution's package manager. See `packaging/debian/control` for the full dependency list.

## Audit History

- **2026-07-24:** Desktop safety policy enforced. Zero gsettings/dconf usage verified.
- **2026-07-24:** Permission validation added to Debian package build.
- **2026-07-24:** Maintainer scripts audited for user data safety.

## License

HotKlip is released under the MIT License. See [LICENSE](LICENSE) for details.