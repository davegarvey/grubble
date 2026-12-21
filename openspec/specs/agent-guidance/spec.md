# agent-guidance Specification

## Purpose

Provides reusable, repository-agnostic guidance for AI agents operating in Grubble-managed projects so agents apply conventional commits accurately before V1, understand default `0.x.x` versioning, and obtain explicit maintainer intent before promoting to `1.0.0`.

## Requirements

### Requirement: Reusable Grubble skill covers consuming repositories
The repository SHALL include a discoverable, reusable Grubble agent skill linked from `README.md`. The skill SHALL be written for agents working in consuming repositories (not only Grubble itself) and SHALL cover:
- initial adoption and `.versionrc.json` configuration (including `allowMajorOnZero`)
- using `grubble preview` (including `--output json`, `--field version`, `--field bump-type`)
- using `grubble bump` (automatic bumps and explicit `--version 1.0.0`)
- both routes to `1.0.0` (deliberate promotion recommended; automatic promotion via `allowMajorOnZero: true`)
- post-V1 behavior (normal major increments regardless of `allowMajorOnZero`)
- requiring explicit maintainer intent before promoting to `1.0.0` or changing `allowMajorOnZero`

#### Scenario: README links to reusable agent skill
- **WHEN** a user or agent reads `README.md`
- **THEN** they SHALL find a direct link to the reusable Grubble skill

### Requirement: Conventional-commit prompt keeps breaking markers accurate on 0.x.x
`.github/prompts/sc.prompt.md` SHALL instruct AI agents to continue marking breaking changes accurately (`!` or `BREAKING CHANGE:`) even while a project is on `0.x.x`, and SHALL clarify that Grubble handles `0.x.x` clamping automatically without requiring agents to downgrade breaking commit labels.

#### Scenario: Breaking changes on 0.x.x remain marked breaking
- **WHEN** an agent follows `.github/prompts/sc.prompt.md` in a `0.x.x` repository and makes a breaking change
- **THEN** the guidance SHALL direct the agent to still mark the commit as breaking (`!` / `BREAKING CHANGE:`)
- **AND** SHALL instruct the agent never to infer authorization to promote to `1.0.0` from breaking commits alone
