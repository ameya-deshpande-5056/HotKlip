# Release Process

This document describes the steps to release a new version of HotKlip.

## Prerequisites

- Maintainer access to the GitHub repository
- All CI checks passing on `main`
- `CHANGELOG.md` updated with release notes

## Release Steps

### 1. Update Changelog

Edit `CHANGELOG.md` and move items from `[Unreleased]` section to the new version entry.

### 2. Commit Changelog

```bash
git add CHANGELOG.md
git commit -m "chore: prepare release vX.Y.Z"
```

### 3. Create Git Tag

```bash
git tag vX.Y.Z
```

The tag name must follow semantic versioning: `v1.0.0`, `v1.1.0`, etc.

### 4. Push Changes and Tag

```bash
git push origin main
git push origin vX.Y.Z
```

### 5. Monitor GitHub Actions

The release workflow (`release.yml`) automatically:

1. Builds release binaries
2. Creates Debian package
3. Extracts changelog notes
4. Creates GitHub Release with:
   - Release title: `HotKlip vX.Y.Z`
   - Release notes from CHANGELOG.md
   - Asset: `hotklip_X.Y.Z_amd64.deb`

### 6. Verify Release

Check the GitHub Releases page:

- Release is published
- `.deb` artifact is attached
- Release notes are correct
- Tag points to the correct commit

## Post-Release

- Announce in discussions if applicable
- Update any starred issues with the new version
- Close milestone if using GitHub Milestones

## Rollback

If a release has critical issues:

1. Delete the GitHub release (does not delete tag)
2. Delete the tag: `git tag -d vX.Y.Z && git push origin :refs/tags/vX.Y.Z`
3. Fix the issue
4. Follow release process again with new patch version (e.g., v1.0.1)
