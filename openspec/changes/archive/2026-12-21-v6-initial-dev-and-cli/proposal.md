# Proposal

## Why

Early-stage projects routinely make breaking changes before declaring a stable API, and automatically jumping from `0.x.x` to `1.0.0` (and incrementing majors afterward) causes version inflation and erodes the meaning of V1. At the same time, Grubble's CLI has accumulated 7+ mutually exclusive flat mode flags with duplicated setup logic across `run()`, `run_release_version()`, and `run_bump_type()` in `src/main.rs`, which has already caused behavioral drift (missing flags and tagging in `--release-version`, missing baseline resolution in `--bump-type`, and `--dry-run` sharing the silent `--raw` code path). Because keeping `0.x.x` releases clamped by default is already a breaking change targeting **v6** (current release is `5.10.3`), v6 is the right boundary to ship both initial-development versioning and a clean subcommand-based CLI with consolidated internals.

## What Changes

- **BREAKING (Versioning default):** When the effective baseline version has major `0` (`0.x.x`), map a detected `major` bump to `minor` by default. Once the version is `1.0.0` or higher, apply existing bump rules unchanged.
- Add a narrowly scoped opt-out (default `false`):
  - `.versionrc.json`: `"allowMajorOnZero": true`
  - CLI: `--allow-major-on-zero` (one-way boolean flag, matching existing Grubble boolean flags)
  - GitHub Action input: `allow-major-on-zero` (omitted input MUST NOT override repository configuration)
- Preserve breaking-change markers in commits, changelogs, and release notes when a major bump is clamped to minor.
- Warn on stderr when `updateMajorTag` is enabled on `0.x.x` with `allowMajorOnZero: false`, without silently altering tag settings.
- Expose `detected_bump_type` separately alongside `bump_type` (the effective bump) in machine-readable JSON output, and explain clamping on stderr in human-readable preview output without polluting raw stdout.
- **BREAKING (CLI surface):** Replace mutually exclusive flat mode flags with subcommands:
  - `grubble bump` (apply automatic bump, or explicit version with `--version <SEMVER>`)
  - `grubble preview` (read-only replacement for `--dry-run`, `--raw`, and `--bump-type`, supporting `--output json`, `--field version`, and `--field bump-type`)
  - `grubble release-from-pr <PR_NUMBER>` (replaces `--release-from-pr`)
  - `grubble changelog latest` (replaces `--changelog-entry`)
  - `grubble config validate` (replaces `--validate-config`)
- Consolidate duplicated internal logic in `src/main.rs` into three shared helpers:
  - unified config + CLI override loader
  - unified baseline (`bump_base`) resolver shared by `bump` and `preview`
  - unified release pipeline (update files → optional changelog → commit → tag → movable tags → push) shared by automatic bumps and explicit `--version` promotions (including `git` preset and no-commit promotions)
- Fix pre-existing internal drifts uncovered during review:
  - fix stale `--dry-run` exit-1 help text (all non-error runs exit `0`)
  - ensure `git::get_last_tag()` respects `config.tag_prefix` instead of hardcoding `v`
- Update `action.yml` to invoke the v6 subcommands, support `allow-major-on-zero` and `release-version` inputs (including `create-pr` for reviewed `1.0.0` promotions), and call `grubble preview --output json` once instead of shelling out twice.
- Update documentation (README, CLI reference, configuration reference, best practices, release workflow with manual `workflow_dispatch` example, v5 → v6 migration guide) covering both routes to `1.0.0` (deliberate promotion via `--version 1.0.0` recommended; automatic promotion via `allowMajorOnZero: true`).
- Add reusable agent-facing Grubble guidance (a discoverable skill linked from README) and update `.github/prompts/sc.prompt.md` so AI agents continue marking breaking changes accurately before V1 and require explicit maintainer intent before promoting to `1.0.0`.

## Capabilities

### New Capabilities
- `initial-development-versioning`: Default `0.x.x` major-to-minor clamping, `allowMajorOnZero` opt-out, preservation of breaking-change markers, floating `v0` tag warning, and explicit promotion to `1.0.0`.
- `cli-subcommands`: V6 subcommand-based CLI surface (`bump`, `preview`, `release-from-pr`, `changelog latest`, `config validate`), shared config/override loader, shared baseline resolver, and shared release pipeline.
- `agent-guidance`: Reusable agent-facing Grubble skill and updated AI conventional-commit guidance for consuming repositories.

### Modified Capabilities
- `machine-readable-output`: Update JSON/text output contracts to v6 subcommands, keep `bump_type` as the effective bump, add `detected_bump_type`, and explain clamping on stderr in human-readable preview output without polluting raw stdout.
- `cli-exit-codes`: Update exit-code requirements to v6 subcommands and align CLI help text with exit-0 behavior for all non-error runs.
- `release-version-flag`: Evolve `--release-version` into `grubble bump --version <SEMVER>` backed by the shared release pipeline (supporting tagging, pushing, branches, `git` preset, no-commit promotions, and full JSON output).
- `initial-version-flag`: Scope `--initial-version` to `grubble bump` and `grubble preview` using the shared baseline resolver so `0.x.x` clamping always sees the same baseline.
- `release-subcommand`: Rename `grubble --release-from-pr <NUMBER>` to `grubble release-from-pr <NUMBER>`.
- `changelog-entry-flag`: Rename `grubble --changelog-entry` to `grubble changelog latest`.
- `action-create-pr-flow`: Forward `allow-major-on-zero` (without overriding config when omitted) and `release-version`, call v6 subcommands, and eliminate duplicate dry-run / no-op CLI calls.

## Impact

- **Code:** `src/main.rs`, `src/config.rs`, `src/analyser.rs`, `src/versioner.rs`, `src/git.rs`
- **Action & Workflows:** `action.yml`, `.github/workflows/ci.yml`, `.github/workflows/version.yml`
- **Tests:** unit tests in `src/` and integration tests in `tests/`
- **Docs & Agent Guidance:** `README.md`, `docs/cli.md`, `docs/configuration.md`, `docs/best-practices.md`, `docs/release-workflow.md`, `docs/ci-cd-patterns.md`, `docs/troubleshooting.md`, new `docs/migration-v5.md` (or v6 migration guide), `.github/prompts/sc.prompt.md`, and a new discoverable Grubble skill for consuming repos
- **Release Target:** Next major release (`v6.0.0`); `allowMajorOnZero: true` is the documented opt-out for previous `0.x.x` → `1.0.0` behavior.
- **Explicitly Out of Scope:** Pre-existing mismatch in `src/changelog.rs` (only checks `!` while `src/analyser.rs` also checks `"breaking change"` text) will remain a separate follow-up issue.
