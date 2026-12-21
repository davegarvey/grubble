# action-create-pr-flow Specification

## Purpose

Defines how the composite GitHub Action coordinates version bumps, release-branch pushes, pull-request creation, and optional auto-merge behavior.

## Requirements

### Requirement: Run bump declares the branch as a step output
The "Run bump" step in `action.yml` SHALL write a `branch=...` line to its `$GITHUB_OUTPUT` so the composite action's declared `branch` output resolves to a real value. The value SHALL be `inputs.branch` when set, `release/v<new_version>` when `inputs.create-pr` is true and the new version differs from the previous version, and empty otherwise.

#### Scenario: explicit branch input
- **WHEN** `inputs.branch` is set to `release/v0.35.0`
- **THEN** the `branch` step output of "Run bump" SHALL be `release/v0.35.0`, regardless of whether a version bump occurred

#### Scenario: auto-generated branch on bump
- **WHEN** `inputs.create-pr` is `true`, `inputs.branch` is empty, and a version bump occurred (new version differs from previous)
- **THEN** the `branch` step output of "Run bump" SHALL be `release/v<new_version>`

#### Scenario: no branch when no bump and no explicit branch
- **WHEN** `inputs.create-pr` is `true`, `inputs.branch` is empty, and no version bump occurred (new version equals previous)
- **THEN** the `branch` step output of "Run bump" SHALL be empty

#### Scenario: no branch when create-pr is false
- **WHEN** `inputs.create-pr` is `false` (or not set) and `inputs.branch` is empty
- **THEN** the `branch` step output of "Run bump" SHALL be empty

### Requirement: Auto-generated release branch is pushed before PR creation
The composite action SHALL contain a step that pushes the auto-generated `release/v<version>` branch to the remote before any step invokes `gh pr create`. The push step SHALL run only when a bump occurred, `inputs.create-pr` is `true`, `inputs.branch` is empty, and the generated branch is non-empty. It SHALL recreate the local branch and force-push it and its tags. The push step SHALL NOT run when `inputs.branch` is set, because grubble's named-branch flow already pushed that branch.

#### Scenario: auto-generated branch is pushed when no explicit branch
- **WHEN** `inputs.create-pr` is `true`, `inputs.branch` is empty, and a version bump occurred
- **THEN** a step SHALL push the branch `release/v<new_version>` to the remote before `gh pr create` is invoked

#### Scenario: explicit branch is not re-pushed by the action
- **WHEN** `inputs.create-pr` is `true` and `inputs.branch` is set to `release`
- **THEN** the action SHALL NOT run a `git push` for the branch

#### Scenario: stale remote branch is overwritten
- **WHEN** a previous run left `release/v0.35.0` on the remote and a new run produces the same version
- **THEN** the push step SHALL recreate the local branch and force-push it so the update succeeds instead of failing with a non-fast-forward error

### Requirement: Create release PR step authenticates with GH_TOKEN
The "Create release PR" step in `action.yml` SHALL set `GH_TOKEN: ${{ github.token }}` (or `GITHUB_TOKEN: ${{ github.token }}`) in its `env:` block, so that `gh pr create` succeeds in the composite-action context.

#### Scenario: gh pr create has auth
- **WHEN** the "Create release PR" step runs
- **THEN** `$GH_TOKEN` SHALL be set in the step environment to `${{ github.token }}` before `gh pr create` is invoked

### Requirement: Create release PR step uses the branch from step outputs
The "Create release PR" step SHALL source its head branch from `${{ steps.bump.outputs.branch }}`, which is populated by the "Run bump" step. The step SHALL NOT reference local shell variables from the "Run bump" step's `run:` block.

#### Scenario: --head is non-empty
- **WHEN** the "Create release PR" step runs and `steps.bump.outputs.branch` is `release/v0.35.0`
- **THEN** `gh pr create --head release/v0.35.0 ...` SHALL be invoked

### Requirement: Enable auto-merge only enables auto-merge
The "Enable auto-merge" step SHALL invoke `gh pr merge --auto --squash` on the URL emitted by the "Create release PR" step's `pr_url` output. The step SHALL NOT contain branch-creation or `git push` logic, and SHALL NOT reference local shell variables from a different `run:` block.

#### Scenario: auto-merge runs after PR is created
- **WHEN** `inputs.auto-merge` is `true`, `inputs.create-pr` is `true`, and a version bump occurred
- **THEN** the "Enable auto-merge" step SHALL run `gh pr merge "${{ steps.pr.outputs.pr_url }}" --auto --squash`

#### Scenario: auto-merge skips when no PR URL
- **WHEN** `steps.pr.outputs.pr_url` is empty
- **THEN** the "Enable auto-merge" step SHALL skip the `gh pr merge` call without error

### Requirement: Step ordering is bump, push, PR, auto-merge
The composite action SHALL execute its PR-flow steps in this order, with each step conditioned to skip when its work is not needed: Run bump, Push release branch when auto-generated, Create release PR, and Enable auto-merge.

#### Scenario: auto-generated branch path ordering
- **WHEN** `inputs.create-pr` is `true`, `inputs.branch` is empty, and a version bump occurred
- **THEN** "Push release branch" SHALL run after "Run bump" and before "Create release PR"

#### Scenario: explicit branch path ordering
- **WHEN** `inputs.create-pr` is `true` and `inputs.branch` is set
- **THEN** "Push release branch" SHALL be skipped, and "Create release PR" SHALL run after "Run bump"

#### Scenario: no-PR path ordering
- **WHEN** `inputs.create-pr` is `false` (or not set)
- **THEN** "Push release branch", "Create release PR", and "Enable auto-merge" SHALL all be skipped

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
