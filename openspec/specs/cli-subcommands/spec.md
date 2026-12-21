# cli-subcommands Specification

## Purpose

Defines the v6 subcommand-based CLI structure (`bump`, `preview`, `release-from-pr`, `changelog latest`, `config validate`) so every operation has an explicit command boundary and shares consistent configuration, baseline resolution, and release behavior.

## Requirements

### Requirement: CLI organizes operations into explicit subcommands
The v6 `grubble` CLI SHALL expose the following subcommands:
- `grubble bump`: calculate and apply a version bump, or apply an explicit version when `--version <SEMVER>` is supplied
- `grubble preview`: read-only preview of the next version and bump type without modifying files, creating commits, or creating tags
- `grubble release-from-pr <PR_NUMBER>`: read-only resolution of a merged release PR to a tag specification
- `grubble changelog latest`: read-only extraction of the latest entry from `CHANGELOG.md`
- `grubble config validate`: strict validation of `.versionrc.json`

Running `grubble` with no subcommand SHALL display usage help and exit non-zero (or require an explicit subcommand).

#### Scenario: Top-level help lists v6 subcommands
- **WHEN** the user runs `grubble --help`
- **THEN** stdout SHALL list `bump`, `preview`, `release-from-pr`, `changelog`, and `config` subcommands

#### Scenario: Legacy flat mode flags are rejected
- **WHEN** the user runs `grubble --bump-type` or `grubble --release-version 1.0.0` or `grubble --dry-run`
- **THEN** Grubble SHALL exit with a non-zero code and a CLI parsing error

### Requirement: Preview and bump share consistent config overrides and baseline resolution
Both `grubble bump` and `grubble preview` SHALL apply the same configuration loading and CLI override rules (`--preset`, `--package-files`, `--tag-prefix`, `--commit-prefix`, `--allow-major-on-zero`) and the same baseline resolution rule (synced tag version when a semver tag is reachable from HEAD; otherwise `--initial-version` or `0.0.0`).

#### Scenario: Preview and bump agree on untagged repo with initial version
- **WHEN** no semver tag is reachable and `--initial-version 0.1.0` is passed with a breaking commit and default config
- **THEN** `grubble preview --initial-version 0.1.0 --output json` and `grubble bump --initial-version 0.1.0 --output json` SHALL report the same `previous_version`, `version`, `bump_type`, and `detected_bump_type`

### Requirement: Preview supports field selection without polluting stdout
`grubble preview` SHALL support:
- default human-readable output (with clamping explanations on stderr)
- `--output json` emitting a single JSON object to stdout
- `--field version` emitting only the predicted version string to stdout (with no stderr chatter unless an error occurs)
- `--field bump-type` emitting only the effective bump type (`major`, `minor`, `patch`, or `none`) to stdout

#### Scenario: Field version stays clean on stdout
- **WHEN** `grubble preview --field version` runs on `0.3.2` with a breaking commit and default config
- **THEN** stdout SHALL contain only `0.4.0`

#### Scenario: Field bump-type reflects effective bump
- **WHEN** `grubble preview --field bump-type` runs on `0.3.2` with a breaking commit and default config
- **THEN** stdout SHALL contain only `minor`

#### Scenario: Human-readable preview explains clamping on stderr
- **WHEN** `grubble preview` runs on `0.3.2` with a breaking commit and default config
- **THEN** stderr SHALL include an explanation that detected `major` was clamped to `minor` under initial-development versioning

### Requirement: Release pipeline respects tag_prefix consistently
When looking up the latest reachable semver tag for baseline and commit range analysis, Grubble SHALL match tags using the configured `tag_prefix` across all presets (including `git`).

#### Scenario: Custom tagPrefix with git preset
- **WHEN** `.versionrc.json` sets `"preset": "git"` and `"tagPrefix": "release-"` and tag `release-0.4.0` is reachable from HEAD
- **THEN** Grubble SHALL recognize `release-0.4.0` as the latest tag and compute the next bump from `0.4.0`
