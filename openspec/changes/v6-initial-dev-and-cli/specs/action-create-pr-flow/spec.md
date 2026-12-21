# Spec Delta

## ADDED Requirements

### Requirement: Action forwards allow-major-on-zero without overriding config when omitted
`action.yml` SHALL declare an optional `allow-major-on-zero` input defaulting to `''` (empty). The Action SHALL pass `--allow-major-on-zero` to `grubble` only when `inputs.allow-major-on-zero == 'true'`. When omitted or empty, the Action SHALL NOT override `.versionrc.json`.

#### Scenario: Omitted allow-major-on-zero preserves repository config
- **WHEN** `.versionrc.json` sets `"allowMajorOnZero": true` and the workflow omits `allow-major-on-zero`
- **THEN** the Action SHALL NOT pass `--allow-major-on-zero` or override the config value
- **AND** a breaking commit on `0.3.2` SHALL promote to `1.0.0`

#### Scenario: Explicit allow-major-on-zero true forwards flag
- **WHEN** a workflow sets `allow-major-on-zero: 'true'`
- **THEN** the Action SHALL include `--allow-major-on-zero` in `CONFIG_ARGS` for preview, bump-type-only, and bump runs

### Requirement: Action supports release-version input for deliberate promotions
`action.yml` SHALL declare an optional `release-version` input defaulting to `''`. When set, the Action SHALL pass `--version <VALUE>` to `grubble bump`, enabling both direct releases and reviewed release PRs (`create-pr: true`) for explicit promotions such as `1.0.0` regardless of `allow-major-on-zero`.

#### Scenario: Manual promotion via release-version and create-pr
- **WHEN** a workflow runs with `release-version: '1.0.0'`, `push: 'true'`, and `create-pr: 'true'`
- **THEN** the Action SHALL invoke `grubble bump --version 1.0.0 ... --output json`
- **AND** SHALL create branch `release/v1.0.0` and open a release PR

### Requirement: Action invokes v6 subcommands and exposes detected-bump-type
`action.yml` SHALL invoke v6 subcommands:
- `bump-type-only: true` → `grubble preview --field bump-type`
- `dry-run: true` → single invocation of `grubble preview --output json`
- normal / promotion run → `grubble bump --output json`
- `release-from-pr` → `grubble release-from-pr <NUMBER> --output json`

The Action SHALL expose `detected-bump-type` as an output alongside `version`, `previous-version`, `bump-type`, `branch`, and `release-spec`.

#### Scenario: Dry-run invokes preview once and populates outputs
- **WHEN** a workflow runs with `dry-run: 'true'` on `0.3.2` with a breaking commit and default config
- **THEN** `action.yml` SHALL invoke `grubble preview --output json` once (without a separate bump-type call)
- **AND** `bump-type` output SHALL be `minor`
- **AND** `detected-bump-type` output SHALL be `major`
