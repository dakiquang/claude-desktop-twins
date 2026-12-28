# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.6.0] - 2026-12-28

The `cdt` commands are the same as in 0.5.0; this release adds a Claude Code plugin.

### Added

- `twins-handoff`, a Claude Code plugin in this repository: it sends a question or a task to
  a session in another account and brings back the answer. Install it in Claude Code with
  `/plugin marketplace add dakiquang/claude-desktop-twins`, then
  `/plugin install twins-handoff@claude-desktop-twins`.
- The README says how sessions in different accounts can message each other, and what other
  tools do well.

## [0.5.0] - 2026-12-26

### Added

- Launch gate for tools built on `cdt`: with `CDT_LAUNCH_GATE` set to a program's
  absolute path, `cdt add` and `cdt import` build an app that asks that program before
  opening. Exit code 10 keeps the account closed; anything else opens it. Off by default,
  and `cdt open` skips it.

### Fixed

- An account with accented letters in its name counts as running also when no UTF-8 locale
  is set, so `cdt rebuild` started by another app refuses to replace it while it is open.
- `cdt add --help` no longer builds an account called "--help". `-h` or `--help` after
  any command prints the usage and exits.

### Changed

- An account name can no longer start with a dash, so a mistyped option never becomes
  an account.

## [0.4.0] - 2026-12-03

### Added

- An account can have its own Claude Code folder: set `CodeConfigDir` in the account's
  file and run `cdt rebuild <account>`. The clone then starts with `CLAUDE_CONFIG_DIR`
  set to that folder, so its Code tab keeps its own sign-in, settings and sessions.
  `cdt list --json` reports the folder, and `cdt remove --purge` leaves it in place.

## [0.3.5] - 2026-12-01

### Fixed

- Adding an account succeeds when its optional custom icon is not set.
- A clone's update block is repaired after an interrupted first write on macOS versions
  where `plutil` prints its errors on standard output.

## [0.3.4] - 2026-11-29

### Fixed

- The default signing certificate is found by its SHA-1, skipping expired ones. An expired `Claude Desktop Twins Signing` certificate no longer makes every `add` and `rebuild` fail, and two certificates with that name no longer make `codesign` refuse it as ambiguous.

## [0.3.3] - 2026-11-29

### Added

- Clones can be signed with a code-signing certificate instead of ad hoc: `CDT_SIGN_IDENTITY`, or a certificate named `Claude Desktop Twins Signing` in the login keychain. The signature then stays the same across rebuilds, so Accessibility and Screen Recording grants (computer use) keep applying. The keychain still asks again after each rebuild. Without one, clones are signed ad hoc as before.

## [0.3.2] - 2026-11-27

### Fixed

- `icon set` and `icon reset` restart macOS's notification services (`usernoted` and `NotificationCenter`, for the current user only) after the rebuild, so notification banners show the new icon instead of a cached old one.

## [0.3.1] - 2026-11-23

### Changed

- `add` and `import --as` refuse the account name `premium`, in any case or punctuation, the same way they refuse `default`: its bundle id would be the one of the Claude Desktop Twins Premium menu bar app.

## [0.3.0] - 2026-11-23

### Added

- Each clone's `Info.plist` records the cdt version that built it under `CDTBuilderVersion`. `add` and `rebuild` write it, so a clone from 0.2.0 or older gets it on its next rebuild.

## [0.2.0] - 2026-11-15

### Added

- `list --json`, `doctor --json` and `sessions list <account> --json`: machine-readable output with a `schema` number; `doctor --json` gives each check a stable id, a level and the fix command.
- `icon set <account> <file.icns>` and `icon reset <account>`: an account's own Dock and Cmd-Tab icon, kept across rebuilds and removed with the account.

### Removed

- `sessions copy` moves to Claude Desktop Twins Premium; the command now says so and changes nothing. `sessions list` stays. v0.1.0 keeps `sessions copy` under the MIT licence.

## [0.1.0] - 2026-11-15

### Added

- `add`, `rebuild` and `remove [--purge]`: build, refresh and delete a per-account clone of Claude.app with its own bundle id, launcher and notification permission. A failed rebuild leaves the previous clone in place.
- `open`, the interactive menu and `list`: fuzzy account matching; a running account is brought forward instead of starting a second instance; stale clones are reported with the exact `rebuild` command.
- `doctor`: checks Claude.app, the helper, each clone's signature, identifier, version, notification permission and running instances, and the native `multiAccount` flag. Runs with no accounts.
- `sessions list` and `sessions copy [--cwd] [--dry-run] [--force]`: copy Code sessions between accounts with a backup first, no overwrites and archive state kept.
- `import <data dir> --as <account>`: adopt an existing data folder.
- `rebuild`, `remove` and `sessions copy --to` need the full account name; `remove --purge` never trashes an imported data dir.
- `uninstall [--purge-data]`: remove every clone, the helper and the registry.
- Each clone blocks its own self-update with Claude's "Block auto-updates" setting in `<data dir>-3p/configLibrary/`, created only when that folder does not exist and removed by `remove` and `uninstall`; `doctor` reports it.
- `cdt-helper`: requests notification permission, reads its status, and focuses a running account.

[Unreleased]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.5...v0.4.0
[0.3.5]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/dakiquang/claude-desktop-twins/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/dakiquang/claude-desktop-twins/releases/tag/v0.1.0
