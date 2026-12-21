# Design

## Context

See [proposal.md](proposal.md) for motivation. Current Grubble (`5.10.3`) keeps all modes as flat boolean flags on `Args` in `src/main.rs` (~903 lines). `run()`, `run_release_version()`, and `run_bump_type()` each duplicate config loading, preset default `package_files`, and CLI overrides. That duplication caused three concrete drifts:
1. `run_release_version()` omits `tag_prefix`/`package_files` overrides, ignores `--tag`/`--push`/`--git-branch`/`--force-push`/`--update-major-tag`/`--update-minor-tag`/`--release-notes`, skips changelog on empty commits, is a no-op on the `git` preset, and emits only `{"version": ...}` in JSON mode.
2. `run_bump_type()` does not compute the effective `bump_base` (`initial_version` or `0.0.0` when untagged).
3. `--dry-run` sets `config.raw = true`, which silences all `log()` calls to stderr.

Separately, `git::get_last_tag()` hardcodes `v[0-9]*.[0-9]*.[0-9]*` whereas `git::get_last_tag_version()` respects `config.tag_prefix`.

## Goals / Non-Goals

**Goals:**
- Apply `0.x.x` major-to-minor clamping in one central function after commit classification and before version calculation.
- Replace flat mode flags with cohesive `clap` subcommands (`bump`, `preview`, `release-from-pr`, `changelog latest`, `config validate`).
- Unify config loading/overrides, baseline resolution, and the release execution pipeline so `bump`, `bump --version`, and `preview` cannot drift.
- Keep `action.yml` calling `grubble` once per step (`preview --output json` for dry-run/bump-type-only; `bump --output json` for releases and promotions).

**Non-Goals:**
- No `--no-allow-major-on-zero` flag in v6 (matches all other boolean CLI flags, which are one-way overrides).
- No environment variable for `allowMajorOnZero`.
- No named versioning policy presets.
- Fixing the pre-existing `"breaking change"` text mismatch in `src/changelog.rs` is deferred to a separate follow-up issue.
- Do not reset existing `1.x+` projects to `0.x.x` or silently change `updateMajorTag` / `updateMinorTag` settings.

## Decisions

### 1. Central clamping helper in `src/analyser.rs` (or `src/versioner.rs`)
Introduce a small pure helper:
```rust
pub fn effective_bump(detected: BumpType, base: &Version, allow_major_on_zero: bool) -> BumpType {
    if detected == BumpType::Major && base.major == 0 && !allow_major_on_zero {
        BumpType::Minor
    } else {
        detected
    }
}
```
- **Why:** Single source of truth called after `analyse_commits()` and before `bump_base.bump(effective)`. Leaves `AnalysisResult` (including `triggering_commits`, `unknown_commits`, and raw detected bump) untouched so breaking-change markers in commits, changelogs, and release notes are preserved verbatim.
- **Alternative considered:** Clamping inside `Version::bump()`. Rejected because `preview` / `bump` need both `detected_bump_type` and effective `bump_type` before computing the new version.

### 2. JSON field naming: `detected_bump_type` alongside `bump_type`
- Keep `bump_type` as the **effective** bump (`major | minor | patch | none`).
- Add `detected_bump_type` (`major | minor | patch | none`) to `preview --output json` and `bump --output json`.
- **Why:** Preserves existing output contract meaning of `bump_type` while making clamping explicit to automation. Avoids `raw_bump_type` because `raw` previously denoted `--raw` mode.

### 3. Shared internal structs in `src/main.rs`
Replace duplicated setup across the three functions with:
- `SharedConfigArgs` (`clap::Args`, flattened into `bump` and `preview`): `--preset`, `--tag-prefix`, `--commit-prefix`, `--package-files`, `--git-user-name`, `--git-user-email`, `--allow-major-on-zero`, `--initial-version`.
- `load_config(shared: &SharedConfigArgs, release: Option<&ReleaseArgs>) -> Config`: single loader applying `.versionrc.json`, preset default `package_files`, and CLI overrides.
- `resolve_baseline(config: &Config, strategy: &dyn Strategy, initial_version: Option<&str>, sync_if_behind: bool) -> BumperResult<Baseline>`: returns `current_version`, `last_tag`, `bump_base`, and handles `--initial-version` validation + file/tag mismatch error / behind-tag sync (only when `sync_if_behind` is true, i.e., automatic `bump`).
- `execute_release(target_version: &Version, previous_version: &Version, commits: &[String], bump: BumpType, detected_bump: BumpType, config: &Config, git_branch: &str, release_notes_message: Option<&str>, output: Output) -> BumperResult<()>`: single pipeline used by both automatic `bump` and explicit `bump --version <SEMVER>`.
  - Updates package files (no-op for `git` preset).
  - If `config.changelog`: generates changelog entry even when `commits.is_empty()` only for explicit `--version` promotions (or emits a version heading with no commit items) — actually, let's check: when `commits.is_empty()` and explicit `--version`, we still want to tag `HEAD` even if no files changed! If `changelog` is enabled and `commits` is non-empty, write entry; if `commits` is empty, skip empty changelog noise unless needed, and still proceed directly to `git::create_tag()` / `git::update_movable_tags()` / `git::push*()`.
  - Commits only if `!all_updated_files.is_empty()`.
  - Tags / updates movable tags if `config.tag`.
  - Pushes if `config.push`.
  - Emits JSON with `version`, `previous_version`, `bump_type`, `detected_bump_type`.

### 4. CLI subcommand structure with `clap` derive
```
grubble
  bump [OPTIONS]          # --version <SEMVER> for explicit release
  preview [OPTIONS]       # --output text|json, --field version|bump-type
  release-from-pr <PR>    # --output text|json
  changelog latest
  config validate
```
- **Why:** Eliminates 7+ mutually exclusive boolean flags and brittle `conflicts_with_all` lists. Makes `--help` self-documenting for humans and AI agents.
- **Note on `--version` collision:** Because `clap` auto-generates `-V, --version` at the root `#[command(version)]`, placing `--version <SEMVER>` on the `bump` subcommand works cleanly in `clap` (or disable auto-version propagation with `propagate_version = false`, which is the default in clap 4). Root `grubble --version` / `-V` continues to print Grubble's own version; `grubble bump --version 1.0.0` sets the target release version.

### 5. `git::get_last_tag` honors `config.tag_prefix`
Unify `git::get_last_tag()` and `git::get_last_semver_tag()` so tag lookup always uses `format!("{}[0-9]*.[0-9]*.[0-9]*", config.tag_prefix)`.
- **Why:** Eliminates inconsistency between `git` preset and file-backed presets when `tagPrefix` is customized.

### 6. Floating `v0` tag warning
Emit a stderr warning whenever `config.update_major_tag && bump_base.major == 0 && !config.allow_major_on_zero` (in `bump` and human-readable `preview`, never in `--field` mode). Do not alter `update_major_tag` or `create_tag`.

### 7. `action.yml` single-invocation flow
- `allow-major-on-zero` input defaults to `''` (empty). Only appended to `CONFIG_ARGS` when equal to `'true'`, so omitted input preserves `.versionrc.json`.
- `release-version` input defaults to `''`. When set, `action.yml` passes `--version "$IN_RELEASE_VERSION"` to `grubble bump` (works with `create-pr`, `tag`, `push`, `changelog`, etc.).
- `bump-type-only: true` runs `grubble preview --field bump-type "${CONFIG_ARGS[@]}"`.
- `dry-run: true` runs `grubble preview --output json "${CONFIG_ARGS[@]}"` once and extracts `version`, `previous_version`, `bump_type`, and `detected_bump_type` from that single JSON payload.
- Normal bump runs `grubble bump "${ARGS[@]}" --output json` and reads the same fields directly (no secondary `--raw` fallback needed on clean no-op when `bump --output json` or `preview --field version` handles no-ops — or keep a single `preview --field version` fallback if `bump` emits empty stdout on no-op).
- Note: Wait — in `bump --output json` when no bump happens, existing contract emits no JSON payload. Keeping `preview --field version` fallback on empty stdout preserves that exact contract, and avoids breaking callers that check for empty stdout on no-op.

### 8. Agent guidance location
Add a reusable skill file at `.agents/skills/grubble/SKILL.md` (or `skills/grubble/SKILL.md` — follow repo convention; the repo already has `.agents/skills/` for OpenSpec skills) and link it prominently from `README.md` under "For AI Users". Write it for agents working in **consuming** repositories, not just Grubble itself.

## Risks / Trade-offs

- **[Breaking CLI surface for v5 users]** → Target `v6.0.0`, document every old → new command mapping clearly in `docs/migration-v5.md` (or `docs/migration-v6.md`) and `README.md`, and keep `action.yml` aligned with the `v6` release tag.
- **[`clap` `--version` flag ambiguity on `bump`]** → Verify with unit/integration tests that `grubble --version` prints Grubble's CLI version while `grubble bump --version 1.0.0` sets the release version.
- **[Explicit `bump --version 1.0.0` on `git` preset with no commits]** → Covered explicitly in `execute_release` tests: still tags `HEAD` and emits JSON output with `previous_version`, `version`, `bump_type`, and `detected_bump_type`.
- **[Stale workflow references]** → Update `.github/workflows/ci.yml` and `.github/workflows/version.yml` in the same PR so CI dogfoods the v6 subcommands end-to-end.
