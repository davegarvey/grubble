# Spec Delta

## ADDED Requirements

### Requirement: bump --version releases an explicit version through the shared pipeline
The `grubble bump` subcommand SHALL accept `--version <SEMVER>` to release the exact specified version via the shared release pipeline, skipping commit-based bump calculation and file-vs-tag sync logic. It SHALL honor `--tag-prefix`, `--package-files`, `--tag`, `--push`, `--git-branch`, `--force-push`, `--update-major-tag`, `--update-minor-tag`, `--release-notes`, `--changelog`, `--git-user-name`, and `--git-user-email`.

#### Scenario: explicit version is written to Cargo.toml without tagging
- **WHEN** `grubble bump --version 1.0.0 --preset rust` runs
- **THEN** `Cargo.toml`'s `version` field SHALL be updated to `1.0.0`
- **AND** no git tag SHALL be created (no `--tag` flag)

#### Scenario: explicit version promotion works on git preset with no commits
- **WHEN** `grubble bump --version 1.0.0 --tag` runs with the `git` preset and no new commits since `v0.9.4`
- **THEN** Grubble SHALL create tag `v1.0.0` on `HEAD`
- **AND** exit with code 0

#### Scenario: explicit version works with allowMajorOnZero false
- **WHEN** `allowMajorOnZero` is `false` and `grubble bump --version 1.0.0 --tag` runs from `0.9.4`
- **THEN** Grubble SHALL release `1.0.0` and create tag `v1.0.0`

### Requirement: bump --version with --changelog generates a CHANGELOG entry
When `--changelog` is combined with `grubble bump --version`, Grubble SHALL generate a CHANGELOG entry for the specified version using commits since the last reachable semver tag when commits exist. If no commits exist since the last tag, Grubble SHALL still proceed with tagging or pushing if requested.

#### Scenario: CHANGELOG entry uses the specified version
- **WHEN** `grubble bump --version 1.0.0 --changelog --preset rust` runs with commits since the last tag
- **THEN** `CHANGELOG.md` SHALL contain a new `## [1.0.0] - <date>` entry
- **AND** a git commit SHALL be created with the updated `Cargo.toml` and `CHANGELOG.md`

### Requirement: bump --version with --output json emits full release metadata
When `--output json` is combined with `grubble bump --version`, Grubble SHALL emit a JSON object containing `version`, `previous_version`, `bump_type`, and `detected_bump_type`.

#### Scenario: JSON output contains full release metadata
- **WHEN** `grubble bump --version 1.0.0 --output json --preset rust` runs from `0.9.4`
- **THEN** stdout SHALL contain a single JSON object with `"version": "1.0.0"`, `"previous_version": "0.9.4"`, `"bump_type": "none"`, and `"detected_bump_type": "none"`
- **AND** the process SHALL exit with code 0

### Requirement: bump --version errors on invalid semver
If the value passed to `grubble bump --version` is not a valid semver string (`X.Y.Z`), Grubble SHALL exit with a non-zero code and an error message on stderr.

#### Scenario: invalid version format
- **WHEN** `grubble bump --version 1.0` runs
- **THEN** Grubble SHALL exit with a non-zero code
- **AND** stderr SHALL contain an error message indicating an invalid version

### Requirement: bump --version respects configured git identity
When creating a commit or tag via `grubble bump --version`, the configured git user name and email SHALL be used from `.versionrc.json` or CLI flags.

#### Scenario: custom git user in commit
- **WHEN** `grubble bump --version 1.0.0 --changelog --git-user-name "bot" --git-user-email "bot@x.com"` runs
- **THEN** the created commit SHALL have author `bot <bot@x.com>`

## REMOVED Requirements

### Requirement: --release-version writes the specified version to package files
**Reason**: Replaced by `grubble bump --version <SEMVER>` in v6.
**Migration**: Use `grubble bump --version <SEMVER>`.

### Requirement: --release-version with --changelog generates a CHANGELOG entry
**Reason**: Replaced by `grubble bump --version <SEMVER> --changelog` in v6.
**Migration**: Use `grubble bump --version <SEMVER> --changelog`.

### Requirement: --release-version with --output json emits the version
**Reason**: Replaced by `grubble bump --version <SEMVER> --output json` in v6.
**Migration**: Use `grubble bump --version <SEMVER> --output json`.

### Requirement: --release-version errors on invalid semver
**Reason**: Replaced by `grubble bump --version <SEMVER>` in v6.
**Migration**: Use `grubble bump --version <SEMVER>`.

### Requirement: --release-version conflicts with incompatible flags
**Reason**: Superseded by v6 subcommands; `grubble bump --version` cannot be combined with `preview`, `release-from-pr`, `changelog`, or `config` subcommands by construction.
**Migration**: Use `grubble bump --version <SEMVER>`.

### Requirement: --release-version respects --git-user-name and --git-user-email
**Reason**: Replaced by `grubble bump --version <SEMVER>` in v6.
**Migration**: Use `grubble bump --version <SEMVER>`.
