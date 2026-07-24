# Contributing to HotKlip

Thank you for your interest in contributing to HotKlip! This document provides guidelines and instructions for contributing.

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers and help them get started
- Focus on constructive feedback
- Respect differing viewpoints and experiences

## How to Contribute

### Reporting Bugs

Before creating a bug report:

1. Check the [existing issues](https://github.com/ameya/HotKlip/issues) for duplicates
2. Update to the latest version if possible
3. Run `hotklip --diagnose` and include the output

Create a bug report with:

- Clear, descriptive title
- Steps to reproduce
- Expected vs actual behavior
- Environment details:
  - OS and version (e.g., Linux Mint 22.1)
  - Desktop environment and version
  - Session type (X11 or Wayland)
  - HotKlip version
- `hotklip --diagnose` output
- Relevant log files from `~/.local/share/hotklip/logs/`

### Suggesting Features

Feature requests should:

- Explain the problem you're trying to solve
- Describe the proposed solution
- Consider alignment with the project's goals (Cinnamon-first, native Linux)
- Respect the desktop safety policy (no gsettings/dconf modifications)

### Pull Requests

#### Before Starting

1. Check existing PRs to avoid duplicate work
2. Open an issue first for significant changes
3. Ensure the change aligns with the project's design principles

#### Development Setup

```bash
# Clone your fork
git clone https://github.com/your-username/HotKlip.git
cd HotKlip

# Install dependencies (Debian/Ubuntu/Mint)
sudo apt install libgtk-4-dev libadwaita-1-dev libsqlite3-dev \
    libx11-dev libxcb1-dev libxcb-keysyms1-dev libxcb-xfixes0-dev \
    libdbus-1-dev pkg-config build-essential xclip xdotool

# Build
cargo build --release

# Run tests
cargo test

# Run the UI
./target/release/hotklip --show

# Run the daemon
./target/release/hotklip-daemon --verbose
```

#### Code Standards

- Follow Rust style guidelines
- Run `cargo fmt` before committing
- Ensure `cargo clippy` passes without warnings
- Add tests for new functionality
- Update documentation for changed behavior
- Update `CHANGELOG.md` for user-facing changes

#### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add image preview generation for PNG files
fix: resolve daemon crash on empty clipboard in Wayland
docs: update README with Debian 12 installation steps
refactor: simplify X11 event loop error handling
test: add safe mode unit tests
```

Format: `<type>(<scope>): <description>`

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

#### Pull Request Process

1. Create a feature branch from `main`
2. Make your changes
3. Ensure all tests pass: `cargo test`
4. Ensure build is clean: `cargo build --release`
5. Run clippy: `cargo clippy -- -D warnings`
6. Format code: `cargo fmt`
7. Update `CHANGELOG.md` under `[Unreleased]`
8. Commit with conventional commit message
9. Push and open a PR against `main`
10. Fill out the PR template completely

#### Review Process

- Maintainers will review within 7 days
- Address all review comments
- Once approved, a maintainer will merge
- PRs must pass CI before merging

## Architecture Guidelines

### Key Principles

1. **Desktop Safety First**: Never modify gsettings, dconf, or Cinnamon settings programmatically
2. **Separation of Concerns**: Daemon handles clipboard/storage; UI handles presentation
3. **D-Bus IPC**: Always use D-Bus for daemon-UI communication
4. **User Privacy**: All data stays local; no network calls
5. **Graceful Degradation**: Provide fallbacks for missing dependencies

### File Locations

- Daemon: `hotklip-daemon/src/`
- UI: `hotklip-ui/src/`
- Shared types: `hotklip-common/src/`
- Packaging: `packaging/`
- Scripts: `scripts/`

## Development Rules

1. Do not rewrite working components without discussion
2. Preserve the desktop safety policy in all changes
3. Maintain backward compatibility for D-Bus API
4. Add logging for new features
5. Handle errors gracefully with user-friendly messages
6. Respect the Cinnamon-first design philosophy

## Release Process

Releases are automated via GitHub Actions:

1. Update `CHANGELOG.md` with release notes
2. Commit changes to `main`
3. Tag the release: `git tag vX.Y.Z`
4. Push the tag: `git push origin vX.Y.Z`
5. GitHub Actions builds and publishes the release

See `RELEASING.md` for detailed steps.

## Questions?

- Open an issue for technical questions
- Check existing documentation first
- Join discussions in relevant issues

Thank you for contributing!