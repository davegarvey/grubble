# CLI Reference (v6)

Grubble v6 uses explicit subcommands. See [migration-v5.md](migration-v5.md) for the v5 flag mapping.

## Subcommands

```bash
grubble preview                        # read-only preview (clamping explained on stderr)
grubble preview --output json          # machine-readable preview with detected_bump_type
grubble preview --field version        # print only the predicted version string
grubble preview --field bump-type      # print effective major | minor | patch | none
grubble bump --push --tag              # bump based on commits since the last tag
grubble bump --changelog               # generate or update CHANGELOG.md
grubble bump --allow-major-on-zero     # allow 0.x.x -> 1.0.0 on detected major bump
grubble bump --version 1.0.0 --tag     # explicitly promote to 1.0.0 (even with no commits)
grubble bump --initial-version 0.1.0   # override baseline for first release (untagged repos)
grubble bump --git-branch release/v0.35.0 --force-push  # push to workflow-owned branch
grubble release-from-pr 79             # resolve a merged release PR to a tag spec
grubble changelog latest               # print the latest entry from CHANGELOG.md
grubble config validate                # strictly validate .versionrc.json
grubble --help                         # full command reference
```

All non-error runs exit `0`, including clean no-ops and `grubble preview`. Use `grubble preview --field bump-type` or `grubble preview --output json` to check whether a bump would occur.

## Shared Flags (`bump` and `preview`)

| Flag | Type | Default | Description |
| --- | --- | --- | --- |
| `--preset` | string | `git` | Versioning strategy: `git`, `rust`, `node`, or `python`. |
| `--tag-prefix` | string | `v` | Prefix for git tags. |
| `--commit-prefix` | string | `chore: bump version` | Prefix for the bump commit message. |
| `--package-files` | string | `""` | Comma-separated list of files to update. |
| `--git-user-name` | string | git's `user.name`, else `grubble-bot` | Author/committer name for grubble's commits and tags. |
| `--git-user-email` | string | git's `user.email`, else `grubble-bot@noreply.local` | Author/committer email for grubble's commits and tags. |
| `--allow-major-on-zero` | bool | `false` | Allow detected major bumps to promote `0.x.x` to `1.0.0`. |
| `--initial-version` | semver | — | Override baseline for untagged repos (default: `0.0.0`). |

## `bump` Flags

| Flag | Type | Default | Description |
| --- | --- | --- | --- |
| `--version` | semver | — | Release this exact version, skipping commit calculation and file/tag sync. |
| `--push` | bool | `false` | Push the commit (and tag) to the remote. |
| `--force-push` | bool | `false` | Force push with `--force-with-lease`. Requires `--git-branch`. |
| `--git-branch` | string | `""` | Push to this branch instead of HEAD. |
| `--tag` | bool | `false` | Create a git tag for the released version. |
| `--release-notes` (`-r`) | bool | `false` | Include release notes in the tag annotation. Requires `--tag`. |
| `--update-major-tag` | bool | `false` | Maintain a floating major tag (warns on `0.x.x` when `allowMajorOnZero` is `false`). |
| `--update-minor-tag` | bool | `false` | Maintain a floating minor tag. |
| `--changelog` | bool | `false` | Generate or update `CHANGELOG.md`. |
| `--quiet` | bool | `false` | Suppress commit list output. |
| `--output` | enum | `text` | `text` or `json`. |

## `preview` Flags

| Flag | Type | Default | Description |
| --- | --- | --- | --- |
| `--output` | enum | `text` | `text` or `json` (mutually exclusive with `--field`). |
| `--field` | enum | — | `version` or `bump-type` (clean stdout, no extra logs). |
| `--quiet` | bool | `false` | Suppress commit list output. |

## JSON Output Examples

```bash
grubble preview --output json
# {
#   "version": "0.4.0",
#   "previous_version": "0.3.2",
#   "bump_type": "minor",
#   "detected_bump_type": "major",
#   "preset": "git",
#   "triggering_commits": ["Major: feat!: break api"],
#   "unknown_commits": []
# }

grubble bump --output json
# {
#   "version": "0.4.0",
#   "previous_version": "0.3.2",
#   "bump_type": "minor",
#   "detected_bump_type": "major"
# }
```

`bump_type` is always the **effective** bump applied. `detected_bump_type` is the unadjusted bump before `0.x.x` clamping.
