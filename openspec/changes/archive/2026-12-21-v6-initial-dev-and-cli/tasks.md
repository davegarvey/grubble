# Tasks

## 1. Initial-Development Versioning & Config

- [ ] 1.1 Add `allow_major_on_zero: bool` (default `false`, serde camelCase `allowMajorOnZero`) to `Config` in `src/config.rs`, with unit tests verifying default `false` and explicit `true` deserialization (`cargo test config`).
- [ ] 1.2 Add `effective_bump(detected: BumpType, base: &Version, allow_major_on_zero: bool) -> BumpType` in `src/analyser.rs`, with unit tests covering `0.3.2` (patch, minor, major clamped, major opted out), `1.3.2` (major unchanged), `0.0.0`, mixed commits, and custom type mappings (`cargo test analyser`).
- [ ] 1.3 Update `git::get_last_tag` in `src/git.rs` to match tags using `config.tag_prefix` (unifying with `get_last_tag_version`) and verify custom `tagPrefix` works with the `git` preset via unit/integration tests.

## 2. Shared Internals & V6 Subcommand CLI

- [ ] 2.1 Refactor `src/main.rs` to introduce `clap` subcommands (`bump`, `preview`, `release-from-pr <PR>`, `changelog latest`, `config validate`), verifying `grubble --help` lists all subcommands, root `grubble --version` still prints Grubble's version, `grubble bump --version <SEMVER>` sets the target release version, and legacy flat mode flags (`--bump-type`, `--dry-run`, `--release-version`, etc.) are rejected with non-zero exit codes.
- [ ] 2.2 Extract `SharedConfigArgs` and `load_config()` in `src/main.rs` so `bump` and `preview` share identical `.versionrc.json` loading, preset default `package_files`, and CLI override logic (including `--allow-major-on-zero` and `--initial-version`). Verify config precedence tests pass.
- [ ] 2.3 Extract `resolve_baseline()` in `src/main.rs` so `bump` and `preview` compute the same `bump_base` (tag-synced version when tagged, `--initial-version` or `0.0.0` when untagged) and verify untagged repos and `--initial-version` error messaging name `bump --version`.
- [ ] 2.4 Extract `execute_release()` in `src/main.rs` and route both automatic `grubble bump` and explicit `grubble bump --version <SEMVER>` through it, supporting `--tag`, `--push`, `--git-branch`, `--force-push`, `--update-major-tag`, `--update-minor-tag`, `--release-notes`, `--changelog`, `git`-preset no-commit tagging, and full JSON output (`version`, `previous_version`, `bump_type`, `detected_bump_type`). Verify with tests across `git`, `rust`, `node`, and `python` presets.
- [ ] 2.5 Implement `grubble preview` output modes (`text` default with clamping explanation and floating `v0` tag warning on stderr; `--output json` with `version`, `previous_version`, `bump_type`, `detected_bump_type`, `preset`, `triggering_commits`, `unknown_commits`; `--field version` clean stdout; `--field bump-type` clean stdout) and fix stale help text so all non-error runs document exit `0`. Verify with integration tests.
- [ ] 2.6 Add integration tests covering changelog `**BREAKING:**` preservation on clamped `0.x.x` releases, floating `v0` tag warning on stderr without mutating tag settings, explicit `1.0.0` promotion with `allowMajorOnZero: false` and no commits, subsequent `1.x.x` → `2.0.0` major increment, and ensuring ordinary `grubble bump` never promotes `0.x.x` to `1.0.0` when `allowMajorOnZero: false`.

## 3. GitHub Action & Workflows

- [ ] 3.1 Update `action.yml` to add `allow-major-on-zero` (default `''`, forwarded only when `'true'` so omitted inputs preserve `.versionrc.json`) and `release-version` (default `''`, forwarded to `grubble bump --version`), expose `detected-bump-type` output, switch all invocations to v6 subcommands, and collapse `dry-run` to a single `grubble preview --output json` call. Verify YAML syntax and action logic in CI tests.
- [ ] 3.2 Update `.github/workflows/ci.yml` and `.github/workflows/version.yml` to use v6 subcommands (`preview`, `bump`, `release-from-pr`, `changelog latest`, `config validate`) and verify workflow YAML is valid.

## 4. Documentation & Agent Guidance

- [ ] 4.1 Update `README.md`, `docs/cli.md`, `docs/configuration.md`, `docs/best-practices.md`, `docs/release-workflow.md` (including a manual `workflow_dispatch` promotion example using `release-version: '1.0.0'`), `docs/ci-cd-patterns.md`, and `docs/troubleshooting.md` to present initial-development `0.x.x` versioning as the normal workflow and document both routes to `1.0.0` (deliberate promotion recommended; automatic promotion via `allowMajorOnZero: true`). Verify markdown links and formatting.
- [ ] 4.2 Add `docs/migration-v5.md` (or v6 migration guide) covering both the `allowMajorOnZero: true` opt-out for previous `0.x.x` → `1.0.0` behavior and the v5 flag → v6 subcommand mapping table. Link it from `README.md`.
- [ ] 4.3 Update `.github/prompts/sc.prompt.md` so AI agents keep marking breaking changes accurately on `0.x.x` and never infer authorization to promote to `1.0.0` from breaking commits alone.
- [ ] 4.4 Add a reusable agent-facing Grubble skill (`.agents/skills/grubble/SKILL.md`) for consuming repositories covering adoption, `.versionrc.json`, `grubble preview`, `grubble bump`, both routes to `1.0.0`, explicit maintainer intent, and post-V1 behavior, and link it from `README.md`.

## 5. Verification

- [ ] 5.1 Run full test suite (`cargo test`) and clippy/build checks (`cargo build --release`) in the worktree and verify all unit and integration tests pass.
- [ ] 5.2 Run `openspec validate v6-initial-dev-and-cli` and verify zero errors before opening the PR.

## Workflow follow-up

- Review and open a PR targeting `v6.0.0` release once implementation is complete.
- Archive the change after the project's review requirements are satisfied.
- File a separate follow-up issue for the pre-existing `"breaking change"` text detection mismatch in `src/changelog.rs`.
