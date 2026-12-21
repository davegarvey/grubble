# Spec Delta

## ADDED Requirements

### Requirement: Output format flag applies to v6 subcommands
The `grubble` CLI SHALL accept `--output` with values `text` (default) and `json` on `bump`, `preview`, and `release-from-pr`. Any other value SHALL exit non-zero with a clear error message naming valid values.

#### Scenario: Default text output on preview
- **WHEN** `grubble preview` runs without `--output`
- **THEN** the output format SHALL be `text`
- **AND** clamping explanations (if any) SHALL be written to stderr

#### Scenario: Invalid output value
- **WHEN** `grubble preview --output yaml` runs
- **THEN** the program SHALL exit with a non-zero code
- **AND** a clear error message naming the valid values SHALL be written to stderr

### Requirement: bump --output json schema includes detected_bump_type
A successful `grubble bump --output json` SHALL emit a single JSON object containing `version`, `previous_version`, effective `bump_type`, and unadjusted `detected_bump_type`. A clean `bump` no-op SHALL exit `0` without emitting a JSON payload. Informational messages SHALL stay off stdout.

#### Scenario: JSON output with a normal bump
- **WHEN** `grubble bump --output json` runs and a version bump is performed
- **THEN** stdout SHALL contain a single JSON object with `version`, `previous_version`, `bump_type`, and `detected_bump_type`
- **AND** the process SHALL exit with code 0

#### Scenario: JSON output with a clamped 0.x.x bump
- **WHEN** `grubble bump --output json` runs on `0.3.2` with a `feat!:` commit and `allowMajorOnZero` is `false`
- **THEN** stdout SHALL contain `"version": "0.4.0"`, `"previous_version": "0.3.2"`, `"bump_type": "minor"`, and `"detected_bump_type": "major"`

#### Scenario: JSON output with a normal no-op
- **WHEN** `grubble bump --output json` runs and no version bump is needed
- **THEN** the process SHALL exit with code 0
- **AND** stdout SHALL contain no JSON payload

### Requirement: preview --output json schema includes detected_bump_type
`grubble preview --output json` SHALL emit a single JSON object containing `version`, `previous_version`, effective `bump_type`, unadjusted `detected_bump_type`, `preset`, `triggering_commits`, and `unknown_commits`. Informational messages SHALL stay off stdout.

#### Scenario: JSON output on preview with no bump
- **WHEN** `grubble preview --output json` runs with no triggering commits
- **THEN** stdout SHALL contain a single JSON object where `version` equals `previous_version`, `bump_type` is `"none"`, `detected_bump_type` is `"none"`, and `triggering_commits` is empty

#### Scenario: JSON output on preview with clamped breaking change
- **WHEN** `grubble preview --output json` runs on `0.3.2` with a `feat!:` commit and `allowMajorOnZero` is `false`
- **THEN** stdout SHALL contain `"version": "0.4.0"`, `"previous_version": "0.3.2"`, `"bump_type": "minor"`, and `"detected_bump_type": "major"`

## REMOVED Requirements

### Requirement: --output flag controls output format
**Reason**: Superseded by v6 subcommand-scoped `--output` requirement.
**Migration**: Pass `--output text|json` to `bump`, `preview`, or `release-from-pr`.

### Requirement: --bump-type --output json schema
**Reason**: Replaced by `grubble preview --output json` and `grubble preview --field bump-type` in v6.
**Migration**: Use `grubble preview --output json` or `grubble preview --field bump-type`.

### Requirement: --raw --output json schema
**Reason**: Replaced by `grubble preview --output json` and `grubble preview --field version` in v6.
**Migration**: Use `grubble preview --output json` or `grubble preview --field version`.

### Requirement: JSON output supports normal bump and dry-run modes
**Reason**: Split into explicit `bump --output json` and `preview --output json` requirements with `detected_bump_type`.
**Migration**: Use `grubble bump --output json` or `grubble preview --output json`.
