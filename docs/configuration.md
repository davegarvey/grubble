# Configuration

Grubble reads `.versionrc.json` from the project root. Flags and file values are merged, with flags winning. Git tags are the default version source.

## Options

| Option | CLI flag | Default | Description |
| --- | --- | --- | --- |
| `preset` | `--preset` | `git` | Versioning strategy: `git`, `rust`, `node`, or `python`. |
| `packageFiles` | `--package-files` | `[]` | JSON array of files to update (for `rust` / `node` / `python`). The CLI flag accepts a comma-separated list. |
| `tagPrefix` | `--tag-prefix` | `v` | Prefix for git tags. |
| `commitPrefix` | `--commit-prefix` | `chore: bump version` | Prefix for the bump commit message. |
| `tag` | `--tag` | `false` | Create a git tag for the new version. |
| `push` | `--push` | `false` | Push the commit (and tag) to the remote. |
| `releaseNotes` | `--release-notes` (`-r`) | `false` | Include release notes in the tag annotation. Requires `tag: true`. |
| `changelog` | `--changelog` | `false` | Generate or update `CHANGELOG.md`. |
| `updateMajorTag` | `--update-major-tag` | `false` | Maintain a floating `v6` tag pointing to the latest `v6.x.x`. Warns on `0.x.x` when `allowMajorOnZero` is `false`. |
| `updateMinorTag` | `--update-minor-tag` | `false` | Maintain a floating `v6.1` tag pointing to the latest `v6.1.x`. |
| `allowMajorOnZero` | `--allow-major-on-zero` | `false` | Allow detected major bumps to promote `0.x.x` to `1.0.0`. Defaults to `false` so initial-development releases stay in `0.x.x`. |
| `gitUserName` | `--git-user-name` | git's `user.name`, else `grubble-bot` | Author and committer name for grubble's commits and tags. |
| `gitUserEmail` | `--git-user-email` | git's `user.email`, else `grubble-bot@noreply.local` | Author and committer email for grubble's commits and tags. |
| `types` | — | see [Commit Types](#commit-types) | Per-type bump behavior. Valid values: `major`, `minor`, `patch`, `none`. |

`packageFiles` uses a JSON array in `.versionrc.json`:

```json
{
  "preset": "python",
  "packageFiles": ["pyproject.toml", "agentflow/main.py"]
}
```

The equivalent CLI input is `--package-files pyproject.toml,agentflow/main.py`.

grubble never writes git config. When `gitUserName` / `gitUserEmail` (or the flags) are set, they apply only to grubble's own commits and tags. Otherwise grubble uses git's configured identity, and falls back to `grubble-bot` only when git has none. In CI, set them to match your bot user (e.g. `github-actions[bot]`); the GitHub Action does this by default.

## Versioning Strategies

The `preset` option controls what files grubble writes.

- **`git`** (default and fallback) — tracks versions via `vX.Y.Z` tags only. No files are modified. Use this for monorepos, projects with their own versioning scheme, and languages that do not have a built-in Grubble preset. Pass the tag-derived version to the project's build or packaging script when an artifact needs an embedded version.
- **`rust`** — updates the `version` field in `Cargo.toml` and refreshes `Cargo.lock`. Pairs with `cargo publish`.
- **`node`** — updates the `version` field in `package.json` and `package-lock.json` (including the root entry under `packages[""]`), leaving key order, indentation, line endings and all other fields unchanged. Pairs with `npm publish`.
- **`python`** — updates the PEP 621 `version` field in `pyproject.toml` (`[project]` / `[tool.poetry]`) and `__version__` / `VERSION` constant lines in listed package files. Pairs with `pip publish` / `twine upload`.

For a project without a supported package manifest, omit `preset` or set it explicitly to `git`:

```json
{
  "preset": "git",
  "changelog": true
}
```

`changelog` is optional for direct tag releases. Enable it for the release-PR flow so the release branch contains a tracked change even when Grubble does not update a package file. Keep `push`, `tag`, and floating-tag options out of shared configuration unless every invocation is intended to perform those actions; set them in the workflow instead.

When switching from `git` to a file-based preset, or when a package file is behind the latest tag, grubble first syncs the file to the tag (with a `chore: sync package version to v...` commit) and then proceeds with the normal bump.

## Changelog Generation

`grubble bump --changelog` writes a `CHANGELOG.md` in [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format:

- `feat:` → **Added**
- `fix:` → **Fixed**
- `perf:`, `refactor:` → **Changed**
- `revert:` → **Removed**
- `security:` → **Security**
- Breaking changes → **Changed** with a **BREAKING:** prefix

The changelog is committed as part of the release.

## Commit Types

Default mappings (override with the `types` option in `.versionrc.json`):

| Commit | Bump |
| --- | --- |
| `!` or `BREAKING CHANGE` | major |
| `feat:` | minor |
| `fix:` | patch |
| `perf:`, `refactor:` | none by default; usually remapped to `patch` or `minor` |
| `docs:`, `test:`, `chore:`, `ci:`, `build:`, `style:` | none |

Custom mapping example:

```json
{
  "types": {
    "perf": "minor",
    "revert": "none"
  }
}
```

## Major / Minor Tag Tracking

When `updateMajorTag` is enabled, grubble maintains a lightweight tag that follows the latest release in its range:

- `v4` → latest `v4.x.x`
- `v4.1` → latest `v4.1.x` (additionally requires `updateMinorTag`)

This is the convention GitHub Actions use, so consumers can reference `uses: owner/repo@v4` and automatically get the latest v4 release.

```bash
grubble bump --tag --push --update-major-tag --update-minor-tag
```

These tags are force-pushed. Anyone who has them checked out locally will need to re-fetch. Only enable this if you follow semver strictly — a breaking change bumps the major and consumers pinned to the old `v6` will pick it up. When `updateMajorTag` is enabled on `0.x.x` with `allowMajorOnZero: false`, Grubble warns that the floating `v0` tag moves across breaking changes without altering your tag settings.

## Initial Development (`0.x.x`) and Graduating to `1.0.0`

By default (`"allowMajorOnZero": false`), breaking commits on `0.x.x` clamp to a `minor` bump while preserving breaking-change markers in commits, changelogs, and release notes.

| Current | Detected bump | Default (`allowMajorOnZero: false`) | `allowMajorOnZero: true` |
| --- | --- | --- | --- |
| `0.3.2` | `patch` | `0.3.3` | `0.3.3` |
| `0.3.2` | `minor` | `0.4.0` | `0.4.0` |
| `0.3.2` | `major` | `0.4.0` | `1.0.0` |
| `1.3.2` | `major` | `2.0.0` | `2.0.0` |

Two supported routes to `1.0.0`:

1. **Deliberate promotion (recommended):** `grubble bump --version 1.0.0 --tag` (or Action input `release-version: '1.0.0'`). Works regardless of `allowMajorOnZero` and even with no triggering commits.
2. **Automatic promotion:** Set `"allowMajorOnZero": true` (or `--allow-major-on-zero` / Action input `allow-major-on-zero: 'true'`). Enabling this does not trigger a release until the next detected major bump.

After reaching `1.0.0`, normal major increments (`1.x.x` → `2.0.0`) apply automatically regardless of `allowMajorOnZero`.
