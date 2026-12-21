# initial-development-versioning Specification

## Purpose

Keeps initial-development releases within `0.x.x` by default by clamping detected major bumps to minor when the effective baseline major version is zero, while providing an explicit opt-out and a deliberate promotion path to `1.0.0`.

## Requirements

### Requirement: Major bumps are clamped to minor on 0.x.x by default
When the effective baseline version has major version `0` and `allowMajorOnZero` is `false` (the default), Grubble SHALL map a detected `major` bump to an effective `minor` bump before version calculation. Patch and minor bumps SHALL remain unchanged. Once the effective baseline version is `1.0.0` or higher, all detected bump rules SHALL apply unchanged regardless of `allowMajorOnZero`.

#### Scenario: Breaking commit on 0.x.x with default config
- **WHEN** the effective baseline version is `0.3.2`, `allowMajorOnZero` is not set, and commits contain `feat!: break api`
- **THEN** the detected bump SHALL be `major`
- **AND** the effective bump SHALL be `minor`
- **AND** the calculated next version SHALL be `0.4.0`

#### Scenario: Patch and minor bumps on 0.x.x remain unchanged
- **WHEN** the effective baseline version is `0.3.2` and `allowMajorOnZero` is `false`
- **THEN** a detected `patch` bump SHALL produce `0.3.3`
- **AND** a detected `minor` bump SHALL produce `0.4.0`

#### Scenario: Breaking commit on 1.x.x is never clamped
- **WHEN** the effective baseline version is `1.3.2` and `allowMajorOnZero` is `false`
- **AND** commits contain `feat!: break api`
- **THEN** both detected and effective bump SHALL be `major`
- **AND** the calculated next version SHALL be `2.0.0`

#### Scenario: Untagged repository defaults to 0.0.0 baseline
- **WHEN** no semver tag is reachable from HEAD, no `--initial-version` is set, and commits contain a breaking change
- **THEN** the baseline version SHALL be `0.0.0`
- **AND** with default config the effective bump SHALL be `minor` producing `0.1.0`

#### Scenario: Custom initial version at 0.x.x vs 1.x.x
- **WHEN** no semver tag is reachable from HEAD and `--initial-version 0.5.0` is supplied with a breaking commit and default config
- **THEN** the effective bump SHALL be `minor` producing `0.6.0`
- **WHEN** `--initial-version 1.0.0` is supplied with a breaking commit and default config
- **THEN** the effective bump SHALL be `major` producing `2.0.0`

#### Scenario: Custom type mapping producing major on 0.x.x
- **WHEN** `.versionrc.json` maps a custom commit type to `"major"`, the effective baseline is `0.2.0`, and `allowMajorOnZero` is `false`
- **THEN** the detected bump SHALL be `major`
- **AND** the effective bump SHALL be `minor` producing `0.3.0`

#### Scenario: Mixed commits containing breaking, feat, and fix on 0.x.x
- **WHEN** commits since `v0.3.2` include `fix:`, `feat:`, and `feat!:` with `allowMajorOnZero` set to `false`
- **THEN** the detected bump SHALL be `major`
- **AND** the effective bump SHALL be `minor` producing `0.4.0`

### Requirement: allowMajorOnZero opts out of 0.x.x clamping
Grubble SHALL support enabling major bumps from `0.x.x` to `1.0.0` via `.versionrc.json` (`"allowMajorOnZero": true`), the CLI flag (`--allow-major-on-zero`), or the GitHub Action input (`allow-major-on-zero`). The default SHALL be `false`. CLI flag `--allow-major-on-zero` SHALL override config when set. An omitted Action input SHALL NOT override repository configuration.

#### Scenario: Config opt-out promotes 0.x.x to 1.0.0 on breaking commit
- **WHEN** `.versionrc.json` sets `"allowMajorOnZero": true`, the baseline is `0.3.2`, and commits contain `feat!: break api`
- **THEN** both detected and effective bump SHALL be `major`
- **AND** the next version SHALL be `1.0.0`

#### Scenario: CLI flag overrides default config
- **WHEN** `.versionrc.json` does not set `allowMajorOnZero` and the user runs `grubble preview --allow-major-on-zero` on `0.3.2` with a breaking commit
- **THEN** the effective bump SHALL be `major` producing `1.0.0`

#### Scenario: Enabling allowMajorOnZero does not trigger a release by itself
- **WHEN** `.versionrc.json` sets `"allowMajorOnZero": true` and there are no bump-triggering commits since `v0.3.2`
- **THEN** the bump SHALL remain `none`

### Requirement: Breaking-change markers are preserved when clamped
Clamping a detected `major` bump to `minor` SHALL NOT alter commit messages, triggering commit classifications, changelog `**BREAKING:**` markers, or release note annotations.

#### Scenario: Changelog keeps breaking marker on clamped 0.x.x release
- **WHEN** `grubble bump --changelog` runs on `0.3.2` with `feat!: drop legacy api` and `allowMajorOnZero` is `false`
- **THEN** the released version SHALL be `0.4.0`
- **AND** the generated `CHANGELOG.md` entry SHALL retain the `**BREAKING:**` marker for that commit

### Requirement: Explicit promotion to 1.0.0 works regardless of allowMajorOnZero
Users SHALL be able to promote directly to `1.0.0` (or any valid semver) via `grubble bump --version 1.0.0` regardless of `allowMajorOnZero` and even when no bump-triggering commits exist. Ordinary automatic `grubble bump` runs without `--version` SHALL never promote from `0.x.x` to `1.0.0` when `allowMajorOnZero` is `false`.

#### Scenario: Deliberate promotion with allowMajorOnZero false and no triggering commits
- **WHEN** the latest tag is `v0.9.4`, `allowMajorOnZero` is `false`, there are no bump-triggering commits, and the user runs `grubble bump --version 1.0.0 --tag`
- **THEN** Grubble SHALL release version `1.0.0` and create tag `v1.0.0`
- **AND** no configuration change SHALL be required for subsequent `1.x.x` → `2.0.0` releases

#### Scenario: Post-promotion major increment applies automatically
- **WHEN** the project has been promoted to `1.0.0`, `allowMajorOnZero` remains `false`, and a later `feat!:` commit is analysed
- **THEN** the effective bump SHALL be `major` producing `2.0.0`

### Requirement: Floating v0 major tag emits a warning when clamping is active
When `updateMajorTag` is enabled, the effective baseline major version is `0`, and `allowMajorOnZero` is `false`, Grubble SHALL emit a warning to stderr explaining the compatibility implications of a floating `v0` tag covering breaking changes. Grubble SHALL NOT silently disable or modify tag settings.

#### Scenario: Warning emitted on v0 floating tag
- **WHEN** `updateMajorTag` is `true`, `allowMajorOnZero` is `false`, and the effective baseline is `0.3.2`
- **THEN** stderr SHALL contain a warning about floating `v0` tags and breaking changes
- **AND** the configured tag behavior SHALL remain unchanged
