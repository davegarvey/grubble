# Migration Guide: v5 to v6

Grubble v6 introduces two breaking changes:

1. **Initial-development (`0.x.x`) versioning by default:** When the current major version is `0`, detected major bumps are clamped to `minor` instead of jumping to `1.0.0`.
2. **Subcommand-based CLI:** Mutually exclusive flat mode flags are replaced with explicit subcommands.

## Keeping Previous `0.x.x` → `1.0.0` Behavior

If you want a breaking commit on `0.x.x` to automatically promote to `1.0.0` (the v5 behavior), set `allowMajorOnZero` to `true`:

- In `.versionrc.json`:
  ```json
  { "allowMajorOnZero": true }
  ```
- On the CLI:
  ```bash
  grubble preview --allow-major-on-zero
  grubble bump --allow-major-on-zero --tag
  ```
- In the GitHub Action:
  ```yaml
  - uses: davegarvey/grubble@v6
    with:
      allow-major-on-zero: 'true'
  ```

Omitting `allow-major-on-zero` in the Action preserves your `.versionrc.json` setting.

## CLI Command Mapping

| v5 | v6 |
| --- | --- |
| `grubble` | `grubble bump` |
| `grubble --push --tag` | `grubble bump --push --tag` |
| `grubble --release-version 1.0.0` | `grubble bump --version 1.0.0` |
| `grubble --dry-run` | `grubble preview` |
| `grubble --raw` | `grubble preview --field version` |
| `grubble --bump-type` | `grubble preview --field bump-type` |
| `grubble --bump-type --output json` | `grubble preview --output json` |
| `grubble --raw --output json` | `grubble preview --output json` |
| `grubble --release-from-pr 42` | `grubble release-from-pr 42` |
| `grubble --changelog-entry` | `grubble changelog latest` |
| `grubble --validate-config` | `grubble config validate` |

## JSON Output Changes

- `bump_type` remains the **effective** bump (`major`, `minor`, `patch`, or `none`).
- `detected_bump_type` is added alongside `bump_type` so automation can see when a `major` bump was clamped to `minor` on `0.x.x`.
- The GitHub Action exposes `detected-bump-type` as an output and adds the `release-version` and `allow-major-on-zero` inputs.
