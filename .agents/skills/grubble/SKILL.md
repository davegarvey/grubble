---
name: grubble
description: Use Grubble for semantic versioning, previews, configuration, initial-development 0.x.x releases, and deliberate promotion to 1.0.0 in any Grubble-managed repository.
---

# Grubble Agent Skill

Use this guide when working in any repository that uses [Grubble](https://github.com/davegarvey/grubble) (CLI or GitHub Action) for semantic versioning.

## Core Rules

1. **Mark breaking changes accurately even on `0.x.x`.** Use `!` (e.g., `feat!: drop legacy api`) or a `BREAKING CHANGE:` footer. Do **not** downgrade breaking commits to `feat:` or `fix:` just because a project is pre-1.0. Grubble clamps detected major bumps to minor on `0.x.x` automatically by default.
2. **Never infer authorization to promote to `1.0.0`.** A breaking commit alone does **not** authorize graduating a project from `0.x.x` to `1.0.0` or enabling `allowMajorOnZero: true`. Always explain both routes to `1.0.0` and obtain explicit maintainer intent first.
3. **Do not advise editing only a package manifest** to force a version. Git tags are the default version source; use `grubble bump --version <SEMVER>` so tags, manifests, and changelogs stay consistent.

## Adoption & Configuration (`.versionrc.json`)

- Default preset is `git` (tags are the source of truth). File-backed presets: `rust`, `node`, `python`.
- Default initial-development behavior (`allowMajorOnZero: false`):
  - `0.3.2` + `patch` → `0.3.3`
  - `0.3.2` + `minor` → `0.4.0`
  - `0.3.2` + `major` (breaking) → `0.4.0` (`detected_bump_type: "major"`, `bump_type: "minor"`)
  - `1.3.2` + `major` (breaking) → `2.0.0`
- Validate configuration with:
  ```bash
  grubble config validate
  ```
- Opt out only when the maintainer explicitly wants breaking commits to promote `0.x.x` → `1.0.0`:
  ```json
  { "allowMajorOnZero": true }
  ```

## Everyday Commands (v6)

- Preview human-readable (clamping explained on stderr; exits `0`):
  ```bash
  grubble preview
  ```
- Preview machine-readable JSON (includes `version`, `previous_version`, `bump_type`, `detected_bump_type`):
  ```bash
  grubble preview --output json
  ```
- Clean single-field outputs for scripts:
  ```bash
  grubble preview --field version
  grubble preview --field bump-type
  ```
- Apply a bump locally or in CI:
  ```bash
  grubble bump --tag
  grubble bump --push --tag --changelog
  ```
- Read the latest changelog entry:
  ```bash
  grubble changelog latest
  ```
- Resolve a merged release PR:
  ```bash
  grubble release-from-pr <PR_NUMBER> --output json
  ```

## Graduating from `0.x.x` to `1.0.0`

When a maintainer asks to move to `1.0.0`, explain both options:

1. **Deliberate promotion (recommended):**
   Explicitly release `1.0.0` via `grubble bump --version 1.0.0` (or the GitHub Action input `release-version: '1.0.0'`), preferably through a reviewed release PR (`create-pr: true`). Works with `allowMajorOnZero: false` and even when there are no bump-triggering commits. No config change is needed afterward.
2. **Automatic promotion:**
   Set `"allowMajorOnZero": true` in `.versionrc.json` (or pass `--allow-major-on-zero` / Action input `allow-major-on-zero: 'true'`). The next detected major bump advances `0.x.x` → `1.0.0`. Enabling this flag does not itself trigger a release.

## Post-V1 Behavior

Once the project reaches `1.0.0`, normal major increments (`1.x.x` → `2.0.0`) apply automatically regardless of `allowMajorOnZero`. Do not reset already released `1.x+` projects back to `0.x.x`.
