# Spec Delta

## ADDED Requirements

### Requirement: changelog latest prints the latest changelog entry
The `grubble changelog latest` subcommand SHALL read `CHANGELOG.md` from the current working directory and print the most recent entry (the first `## [version]` section). If `CHANGELOG.md` does not exist, is empty, or has no version entries, it SHALL print nothing and exit `0`.

#### Scenario: CHANGELOG.md exists with multiple entries
- **WHEN** the user runs `grubble changelog latest` and `CHANGELOG.md` contains entries for `5.2.3` (latest) and `5.2.2`
- **THEN** the command SHALL print the full `5.2.3` entry and exit `0`

#### Scenario: CHANGELOG.md exists with a single entry
- **WHEN** the user runs `grubble changelog latest` and `CHANGELOG.md` contains one version entry
- **THEN** the command SHALL print that complete entry and exit `0`

#### Scenario: CHANGELOG.md does not exist
- **WHEN** the user runs `grubble changelog latest` and `CHANGELOG.md` does not exist
- **THEN** the command SHALL print nothing and exit `0`

#### Scenario: CHANGELOG.md is empty
- **WHEN** the user runs `grubble changelog latest` and `CHANGELOG.md` is empty
- **THEN** the command SHALL print nothing and exit `0`

#### Scenario: CHANGELOG.md has only the header
- **WHEN** the user runs `grubble changelog latest` and `CHANGELOG.md` has a header but no version entries
- **THEN** the command SHALL print nothing and exit `0`

### Requirement: changelog latest is read-only
The `grubble changelog latest` subcommand SHALL NOT modify any files, create any commits, or make any network calls.

#### Scenario: side-effect-free
- **WHEN** the user runs `grubble changelog latest`
- **THEN** no files SHALL be written, no git commands SHALL be executed, and no network calls SHALL be made

### Requirement: changelog latest is documented in help and README
The `changelog latest` subcommand SHALL appear in `grubble changelog --help` and in the README CLI usage section.

#### Scenario: grubble --help lists changelog subcommand
- **WHEN** the user runs `grubble --help`
- **THEN** the output SHALL list the `changelog` subcommand

#### Scenario: README includes changelog latest
- **WHEN** the user reads the README CLI usage section
- **THEN** the section SHALL list `changelog latest` with a brief description

## REMOVED Requirements

### Requirement: --changelog-entry prints the latest changelog entry
**Reason**: Replaced by `grubble changelog latest` in v6.
**Migration**: Use `grubble changelog latest`.

### Requirement: --changelog-entry is a read-only flag
**Reason**: Replaced by `grubble changelog latest` in v6.
**Migration**: Use `grubble changelog latest`.

### Requirement: --changelog-entry is documented in --help and README
**Reason**: Replaced by `grubble changelog latest` in v6.
**Migration**: Document `grubble changelog latest`.
