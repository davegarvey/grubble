# Spec Delta

## ADDED Requirements

### Requirement: --initial-version provides a shared baseline when no tag exists
When `--initial-version <SEMVER>` is set on `grubble bump` or `grubble preview` and no semver tag is reachable from HEAD, Grubble SHALL use that version as the baseline for both `0.x.x` clamping and version calculation across all commits from the beginning of history.

#### Scenario: initial version with preview --field bump-type on a fresh repo
- **WHEN** `grubble preview --initial-version 0.1.0 --field bump-type` runs in a repository with no tags and two commits (`fix: first`, `fix: second`)
- **THEN** stdout SHALL contain `patch`

#### Scenario: initial version with preview --field bump-type on a repo with a feat commit
- **WHEN** `grubble preview --initial-version 0.0.0 --field bump-type` runs in a repository with no tags and one commit (`feat: add login`)
- **THEN** stdout SHALL contain `minor`

#### Scenario: initial version with breaking commit clamps on 0.x.x
- **WHEN** `grubble preview --initial-version 0.1.0 --field bump-type` runs in a repository with no tags and `feat!: breaking change` with default config
- **THEN** stdout SHALL contain `minor`

#### Scenario: initial version with empty commit history
- **WHEN** `grubble preview --initial-version 1.0.0 --field bump-type` runs in a repository with no tags and no commits since the initial commit
- **THEN** stdout SHALL contain `none`

#### Scenario: initial version with normal bump flow creates the first tag
- **WHEN** `grubble bump --initial-version 0.1.0 --preset rust --tag` runs in a repository with no tags, a `Cargo.toml` containing `version = "0.1.0"`, and a `fix: bugfix` commit
- **THEN** `Cargo.toml` SHALL be updated to `0.1.1`
- **AND** a git tag `v0.1.1` SHALL be created

#### Scenario: initial version with preview --field version outputs bumped version
- **WHEN** `grubble preview --initial-version 0.5.0 --field version` runs in a repository with no tags and a `feat: add feature` commit
- **THEN** stdout SHALL contain `0.6.0`
- **AND** no files SHALL be modified

#### Scenario: initial version with preview exits 0 when a bump would happen
- **WHEN** `grubble preview --initial-version 0.1.0` runs in a repository with no tags and any conventional commit
- **THEN** the process SHALL exit with code 0

### Requirement: --initial-version works with the default git preset on v6 subcommands
When no preset is configured (the default `git` preset), `--initial-version` SHALL remain valid on both `grubble bump` and `grubble preview`.

#### Scenario: --initial-version with git preset
- **WHEN** `grubble preview --initial-version 0.1.0 --field bump-type` runs in a repository with no tags and a `feat:` commit
- **THEN** stdout SHALL contain `minor`

## MODIFIED Requirements

### Requirement: --initial-version errors when a tag already exists
If a semver tag is reachable from HEAD when `--initial-version` is set on `grubble bump` or `grubble preview`, Grubble SHALL exit with a non-zero code and an error message on stderr naming the existing tag and suggesting `grubble bump --version` instead.

#### Scenario: tag exists on HEAD
- **WHEN** `grubble bump --initial-version 0.1.0` runs in a repository where tag `v0.5.0` is an ancestor of HEAD
- **THEN** Grubble SHALL exit with a non-zero code
- **AND** stderr SHALL contain `v0.5.0`
- **AND** stderr SHALL contain `bump --version`

### Requirement: --initial-version validates semver format
If the value passed to `--initial-version` is not a valid semver string, Grubble SHALL exit with a non-zero code and an error message.

#### Scenario: invalid semver format
- **WHEN** `grubble preview --initial-version not-a-version` runs
- **THEN** Grubble SHALL exit with a non-zero code
- **AND** stderr SHALL contain an error message about invalid version format

## REMOVED Requirements

### Requirement: --initial-version provides a baseline when no tag exists
**Reason**: Superseded by shared baseline behavior across `grubble bump` and `grubble preview` in v6.
**Migration**: Use `grubble bump --initial-version` or `grubble preview --initial-version`.

### Requirement: --initial-version works with the default git preset
**Reason**: Superseded by v6 subcommands requirement.
**Migration**: Use `grubble bump --initial-version` or `grubble preview --initial-version`.

### Requirement: --initial-version conflicts with --release-version and --release-from-pr
**Reason**: Subcommands isolate `release-from-pr` and `changelog latest`. On `grubble bump`, `--initial-version` SHALL conflict with `--version`.
**Migration**: Pass `--initial-version` only on `grubble bump` (without `--version`) or `grubble preview`.

### Requirement: --initial-version cannot be combined with --changelog-entry
**Reason**: `changelog latest` is its own subcommand in v6.
**Migration**: Run `grubble changelog latest` separately.
