use crate::config::Config;
use crate::error::{BumperError, BumperResult};
use crate::versioner::Version;
use std::process::Command;
use std::sync::OnceLock;

const DEFAULT_USER_NAME: &str = "grubble-bot";
const DEFAULT_USER_EMAIL: &str = "grubble-bot@noreply.local";

/// Author and committer environment applied to every git command grubble runs.
static IDENTITY_ENV: OnceLock<Vec<(String, String)>> = OnceLock::new();

fn run_git_command(args: &[&str]) -> BumperResult<String> {
    let identity = IDENTITY_ENV.get().map(Vec::as_slice).unwrap_or_default();
    let output = Command::new("git")
        .args(args)
        .envs(identity.iter().map(|(k, v)| (k, v)))
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .output()
        .map_err(|e| BumperError::GitError(format!("Failed to execute git: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let message = if !stderr.is_empty() {
            stderr.to_string()
        } else if !stdout.is_empty() {
            stdout.to_string()
        } else {
            "Unknown error".to_string()
        };
        return Err(BumperError::GitError(message));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Return the most recent reachable full semver tag matching `tag_prefix`
/// (e.g., `v5.2.0`, `release-0.4.0`). Excludes floating major/minor tags
/// (e.g., `v5`, `v4.1`) that GitHub Actions uses for version references.
/// When multiple semver tags point to the same commit (e.g., `v0.9.4` and
/// an explicit `v1.0.0` promotion on HEAD), the highest semver tag wins.
pub fn get_last_tag(tag_prefix: &str) -> BumperResult<Option<String>> {
    let pattern = format!("{}[0-9]*.[0-9]*.[0-9]*", tag_prefix);
    let described =
        match run_git_command(&["describe", "--tags", "--abbrev=0", "--match", &pattern]) {
            Ok(tag) if !tag.is_empty() => Some(tag),
            _ => None,
        };

    let Some(base_tag) = described else {
        return Ok(None);
    };

    // If multiple matching semver tags point to the same commit as `base_tag`,
    // pick the highest parsed semver so explicit promotions on HEAD win.
    if let Ok(co_located) = run_git_command(&["tag", "--points-at", &base_tag, "--list", &pattern])
    {
        let mut best: Option<(Version, String)> = None;
        for tag in co_located.lines().filter(|l| !l.is_empty()) {
            let ver_str = tag.strip_prefix(tag_prefix).unwrap_or(tag);
            if let Ok(ver) = Version::parse(ver_str) {
                if best.as_ref().is_none_or(|(b, _)| ver > *b) {
                    best = Some((ver, tag.to_string()));
                }
            }
        }
        if let Some((_, tag)) = best {
            return Ok(Some(tag));
        }
    }

    Ok(Some(base_tag))
}

pub fn get_last_tag_version(config: &Config) -> BumperResult<Option<Version>> {
    let last_tag = get_last_tag(&config.tag_prefix)?;

    if let Some(tag) = last_tag {
        let prefix = &config.tag_prefix;
        let version_str = if tag.starts_with(prefix) {
            &tag[prefix.len()..]
        } else {
            &tag
        };

        Ok(Some(Version::parse(version_str)?))
    } else {
        Ok(None)
    }
}

pub fn get_commits_since_tag(last_tag: Option<&str>) -> BumperResult<Vec<String>> {
    let output = if let Some(tag) = last_tag {
        let range = format!("{}..HEAD", tag);
        run_git_command(&["log", &range, "--pretty=%s"])?
    } else {
        run_git_command(&["log", "--pretty=%s"])?
    };

    if output.is_empty() {
        return Ok(vec![]);
    }

    Ok(output
        .lines()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

pub fn commit_changes(version: &str, files: &[String], commit_prefix: &str) -> BumperResult<()> {
    if files.is_empty() {
        return Ok(());
    }

    let mut add_args = vec!["add"];
    for file in files {
        add_args.push(file);
    }
    run_git_command(&add_args)?;

    let commit_message = format!("{} to {}", commit_prefix, version);
    run_git_command(&["commit", "-m", &commit_message])?;

    Ok(())
}

pub fn create_tag(version: &str, tag_prefix: &str, message: Option<&str>) -> BumperResult<()> {
    let tag_name = format!("{}{}", tag_prefix, version);

    if let Some(msg) = message {
        run_git_command(&["tag", "-a", &tag_name, "-m", msg])?;
    } else {
        run_git_command(&["tag", &tag_name])?;
    }

    Ok(())
}

/// Choose the identity for grubble's own commits and tags without writing
/// git config. An explicit name or email wins; otherwise git's configured
/// identity is used, and grubble-bot applies only when git has none.
pub fn set_identity(user_name: Option<&str>, user_email: Option<&str>) {
    let mut env = Vec::new();
    for (field, explicit, config_key, default) in [
        ("NAME", user_name, "user.name", DEFAULT_USER_NAME),
        ("EMAIL", user_email, "user.email", DEFAULT_USER_EMAIL),
    ] {
        let value = match explicit.filter(|v| !v.is_empty()) {
            Some(v) => v,
            None if identity_configured(field, config_key) => continue,
            None => default,
        };
        env.push((format!("GIT_AUTHOR_{field}"), value.to_string()));
        env.push((format!("GIT_COMMITTER_{field}"), value.to_string()));
    }
    let _ = IDENTITY_ENV.set(env);
}

fn identity_configured(field: &str, config_key: &str) -> bool {
    let env_set = |name: &str| std::env::var(name).is_ok_and(|v| !v.is_empty());
    env_set(&format!("GIT_AUTHOR_{field}"))
        || env_set(&format!("GIT_COMMITTER_{field}"))
        || (field == "EMAIL" && env_set("EMAIL"))
        || run_git_command(&["config", "--get", config_key]).is_ok_and(|v| !v.is_empty())
}

pub fn push(branch: &str) -> BumperResult<()> {
    if !branch.is_empty() {
        ensure_local_branch(branch)?;
    }
    if branch.is_empty() {
        run_git_command(&["push"])?;
    } else {
        run_git_command(&["push", "--set-upstream", "origin", branch])?;
    }
    run_git_command(&["push", "--tags"])?;
    Ok(())
}

fn ensure_local_branch(branch: &str) -> BumperResult<()> {
    let _ = run_git_command(&["branch", branch]);
    Ok(())
}

/// Push commits to a named branch, optionally with --force-with-lease.
/// Uses --force-with-lease instead of plain --force to prevent overwriting
/// upstream changes that the local ref doesn't know about. This is
/// the correct choice when re-creating a workflow-owned branch from
/// a different parent commit (e.g., when a release branch needs to
/// be rebased to a new main HEAD).
///
/// # Panics
/// Panics if `branch` is empty — callers must validate the branch name
/// before calling. This is enforced at the CLI arg layer by the
/// `--force-push` / `--git-branch` validation.
pub fn push_branch(branch: &str, force_with_lease: bool) -> BumperResult<()> {
    assert!(
        !branch.is_empty(),
        "push_branch requires a non-empty branch name"
    );
    ensure_local_branch(branch)?;
    let mut args = vec!["push"];
    if force_with_lease {
        args.push("--force-with-lease");
    }
    args.push("--set-upstream");
    args.push("origin");
    args.push(branch);
    run_git_command(&args)?;
    run_git_command(&["push", "--tags"])?;
    Ok(())
}

/// Update major and/or minor version tags to point to the current commit.
/// Creates lightweight tags that can be force-pushed to update on remote.
/// This is useful for GitHub Actions and libraries that want users to reference
/// by major version (e.g., @v4) and automatically get the latest release.
///
/// # Arguments
/// * `version` - The semantic version being released
/// * `tag_prefix` - Prefix for tags (typically "v")
/// * `update_major` - Whether to create/update the major version tag (e.g., v4)
/// * `update_minor` - Whether to create/update the minor version tag (e.g., v4.1)
pub fn update_movable_tags(
    version: &Version,
    tag_prefix: &str,
    update_major: bool,
    update_minor: bool,
) -> BumperResult<()> {
    if update_major {
        let major_tag = format!("{}{}", tag_prefix, version.major);
        // Delete local tag if exists (ignore errors if it doesn't exist)
        let _ = run_git_command(&["tag", "-d", &major_tag]);
        // Create new lightweight tag pointing to current commit
        run_git_command(&["tag", &major_tag])?;
    }

    if update_minor {
        let minor_tag = format!("{}{}.{}", tag_prefix, version.major, version.minor);
        // Delete local tag if exists (ignore errors if it doesn't exist)
        let _ = run_git_command(&["tag", "-d", &minor_tag]);
        // Create new lightweight tag pointing to current commit
        run_git_command(&["tag", &minor_tag])?;
    }

    Ok(())
}

/// Push commits and force-push tags to remote.
/// Uses --force to allow major/minor version tags to be updated to point
/// to newer commits. This is necessary for maintaining moving tags.
///
/// # Warning
/// Force-pushing tags can affect users who have those tags checked out locally.
/// Only use this when maintaining moving major/minor version tags.
pub fn push_with_force_tags(branch: &str) -> BumperResult<()> {
    if !branch.is_empty() {
        ensure_local_branch(branch)?;
    }
    if branch.is_empty() {
        run_git_command(&["push"])?;
    } else {
        run_git_command(&["push", "--set-upstream", "origin", branch])?;
    }
    // Force push tags to update major/minor tags on remote
    run_git_command(&["push", "--tags", "--force"])?;
    Ok(())
}
