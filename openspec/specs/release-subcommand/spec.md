# release-subcommand Specification

## Purpose
Defines the `grubble --release-from-pr <NUMBER>` flag: resolves a merged release PR to a tag specification (version, tag name, major tag name, merge commit SHA, PR title and body) via the GitHub API. Used by the version workflow post-merge to create the tag and GitHub Release on the main merge commit.

## Requirements

### Requirement: release-from-pr subcommand resolves a merged release PR to a tag spec
The `grubble release-from-pr <NUMBER>` subcommand SHALL resolve the given merged release PR to a tag specification as JSON (`--output json`) or text (default) containing `version`, `tag_name`, `major_tag_name`, `merge_commit_sha`, `title`, and `body`. It SHALL exit `0` on success and non-zero if the PR is not found, not merged, or its head branch does not match `release/v<version>`.

#### Scenario: grubble release-from-pr 79 --output json
- **WHEN** the user runs `grubble release-from-pr 79 --output json` and PR #79 is a merged release PR with head branch `release/v5.2.2` and merge commit `5826431`
- **THEN** the command SHALL print a JSON object with `version`, `tag_name`, `major_tag_name`, `merge_commit_sha`, `title`, and `body` and exit `0`

#### Scenario: PR is not merged
- **WHEN** the user runs `grubble release-from-pr <num>` and the PR is open (not merged)
- **THEN** the command SHALL print an error to stderr and exit non-zero

#### Scenario: PR head branch does not match release pattern
- **WHEN** the user runs `grubble release-from-pr <num>` and the PR's head branch is `feature-x`
- **THEN** the command SHALL print an error to stderr and exit non-zero

#### Scenario: PR does not exist
- **WHEN** the user runs `grubble release-from-pr 99999` and no PR with that number exists
- **THEN** the command SHALL print an error to stderr and exit non-zero

### Requirement: release-from-pr subcommand authenticates with the GitHub API
The `grubble release-from-pr` subcommand SHALL authenticate using `GH_TOKEN` or `GITHUB_TOKEN`. If neither is set, it SHALL print an error to stderr and exit non-zero.

#### Scenario: GH_TOKEN is set
- **WHEN** the `GH_TOKEN` environment variable is set to a valid GitHub token
- **THEN** the subcommand SHALL use it to authenticate against the GitHub API

#### Scenario: no token is set
- **WHEN** neither `GH_TOKEN` nor `GITHUB_TOKEN` is set
- **THEN** the command SHALL print an error to stderr explaining that a GitHub token is required and exit non-zero

### Requirement: release-from-pr subcommand is documented in help and README
The `release-from-pr` subcommand SHALL appear in `grubble --help` and in the README CLI usage section.

#### Scenario: grubble --help lists release-from-pr
- **WHEN** the user runs `grubble --help`
- **THEN** the output SHALL list the `release-from-pr` subcommand
