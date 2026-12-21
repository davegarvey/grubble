# Spec Delta

## MODIFIED Requirements

### Requirement: Normal run exits 0 on success
The `grubble bump` subcommand SHALL exit with code 0 when the program completes successfully, regardless of whether a version bump was performed.

#### Scenario: Successful bump
- **WHEN** `grubble bump` runs and a version bump is required
- **THEN** the program exits with code 0

#### Scenario: Clean no-op
- **WHEN** `grubble bump` runs and no version bump is required (no commits since the last tag, or no triggering commits)
- **THEN** the program exits with code 0
- **AND** logs a message indicating no bump is required

#### Scenario: Successful bump with push and tag
- **WHEN** `grubble bump --push --tag` runs and a version bump is performed
- **THEN** the program exits with code 0

### Requirement: Non-zero exit on error
The `grubble` CLI SHALL exit with a non-zero code when an error occurs (git failure, missing file, invalid version, invalid config, etc.) and SHALL write a description of the error to stderr.

#### Scenario: Git command failure
- **WHEN** `grubble bump` runs and an underlying git command fails
- **THEN** the program exits with a non-zero code
- **AND** the error description is written to stderr

#### Scenario: Missing package file
- **WHEN** `grubble bump --preset rust` runs in a directory without a `Cargo.toml`
- **THEN** the program exits with a non-zero code
- **AND** the error description is written to stderr

## ADDED Requirements

### Requirement: Preview exits 0 in all non-error cases
The `grubble preview` subcommand SHALL exit with code 0 in every case where the program completes successfully, including when no bump is needed. Callers gating on whether a bump would occur SHALL inspect `grubble preview --field bump-type` or `grubble preview --output json`, not the exit code. CLI help text SHALL accurately describe this exit-0 contract.

#### Scenario: No commits since tag
- **WHEN** `grubble preview --field bump-type` runs with no commits since the last tag
- **THEN** the program exits with code 0
- **AND** prints `none` to stdout

#### Scenario: Bump would occur on preview
- **WHEN** `grubble preview` runs and a bump would be needed
- **THEN** the program exits with code 0
- **AND** no files are modified, no commits are created, and no tags are created

## REMOVED Requirements

### Requirement: --bump-type exits 0 in all non-error cases
**Reason**: Replaced by `grubble preview --field bump-type` in v6.
**Migration**: Use `grubble preview --field bump-type`.

### Requirement: --dry-run exits 0 on success
**Reason**: Replaced by `grubble preview` in v6.
**Migration**: Use `grubble preview`.
