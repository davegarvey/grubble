use clap::{Args as ClapArgs, Parser, Subcommand, ValueEnum};
use std::process;

mod analyser;
mod changelog;
mod config;
mod error;
mod git;
mod output;
mod strategy;
mod versioner;

use analyser::{analyse_commits, effective_bump, BumpType};
use config::Config;
use error::{BumperError, BumperResult};
use output::Output;
use strategy::load_strategy;

#[derive(Debug)]
enum ExitCode {
    Ok,
    NoBump,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum PreviewField {
    Version,
    BumpType,
}

#[derive(Parser, Debug)]
#[command(name = "grubble", version)]
#[command(
    about = "Automatic semantic versioning based on conventional commits",
    long_about = "Grubble - Automatic Semantic Versioning

Grubble analyzes conventional commits since the last version tag and computes
the next semantic version. By default, initial-development releases (0.x.x)
clamp detected major bumps to minor unless allowMajorOnZero is enabled.

Version Bump Rules (default):
  - feat:         -> minor bump
  - fix:          -> patch bump
  - feat!: / !:   -> major bump (clamped to minor on 0.x.x by default)

All non-error runs exit 0. Use `grubble preview --field bump-type` or
`grubble preview --output json` to check whether a bump would occur.

Common Usage:
  grubble preview                        # Preview next version and bump type
  grubble preview --output json          # Machine-readable preview
  grubble preview --field version        # Print only the next version string
  grubble preview --field bump-type      # Print major/minor/patch/none
  grubble bump --push --tag              # Bump, tag, and push
  grubble bump --version 1.0.0 --tag     # Explicitly promote to 1.0.0
  grubble release-from-pr 42             # Resolve a merged release PR
  grubble changelog latest               # Print latest CHANGELOG.md entry
  grubble config validate                # Validate .versionrc.json"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Calculate and apply a version bump, or release an explicit version
    Bump(BumpArgs),

    /// Read-only preview of the next version and bump type
    Preview(PreviewArgs),

    /// Resolve a merged release PR to a tag spec for post-merge automation
    ReleaseFromPr {
        /// Pull request number to resolve
        #[arg(value_name = "PR_NUMBER")]
        pr_number: u32,

        /// Output format
        #[arg(long, value_enum, default_value_t = Output::Text)]
        output: Output,
    },

    /// Read-only CHANGELOG.md utilities
    Changelog {
        #[command(subcommand)]
        command: ChangelogCommand,
    },

    /// Configuration utilities
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
}

#[derive(Subcommand, Debug)]
enum ChangelogCommand {
    /// Print the latest entry from CHANGELOG.md (read-only)
    Latest,
}

#[derive(Subcommand, Debug)]
enum ConfigCommand {
    /// Strictly validate .versionrc.json and exit without making changes
    Validate,
}

#[derive(ClapArgs, Debug, Default)]
struct SharedConfigArgs {
    /// Versioning strategy (node, rust, python, git)
    #[arg(long)]
    preset: Option<String>,

    /// Prefix for git tags (default: v)
    #[arg(long)]
    tag_prefix: Option<String>,

    /// Prefix for commit messages
    #[arg(long)]
    commit_prefix: Option<String>,

    /// Comma-separated list of files to update (for node/rust/python preset)
    #[arg(long)]
    package_files: Option<String>,

    /// Git user name for commits
    #[arg(long)]
    git_user_name: Option<String>,

    /// Git user email for commits
    #[arg(long)]
    git_user_email: Option<String>,

    /// Allow detected major bumps to promote 0.x.x to 1.0.0
    #[arg(long)]
    allow_major_on_zero: bool,

    /// Override the baseline version for first-release detection (default: 0.0.0).
    /// Only valid when no semver tag is reachable from HEAD.
    #[arg(long, value_name = "SEMVER")]
    initial_version: Option<String>,
}

#[derive(ClapArgs, Debug)]
struct BumpArgs {
    #[command(flatten)]
    shared: SharedConfigArgs,

    /// Release this exact semver version, skipping commit bump calculation and
    /// file-vs-tag sync logic. Works regardless of allowMajorOnZero.
    #[arg(
        long = "version",
        value_name = "SEMVER",
        conflicts_with = "initial_version"
    )]
    release_version: Option<String>,

    /// Push changes to remote
    #[arg(short, long)]
    push: bool,

    /// Force push changes to remote (uses --force-with-lease).
    /// Requires --git-branch to be set.
    #[arg(long, requires = "git_branch")]
    force_push: bool,

    /// Push to this branch instead of HEAD (e.g., release/v0.35.0).
    #[arg(long, default_value = "")]
    git_branch: String,

    /// Suppress commit list output
    #[arg(short, long)]
    quiet: bool,

    /// Create git tag for the version
    #[arg(short, long)]
    tag: bool,

    /// Include release notes in the git tag annotation
    #[arg(short = 'r', long)]
    release_notes: bool,

    /// Update major version tag (e.g., v4 -> v4.x.x)
    #[arg(long)]
    update_major_tag: bool,

    /// Update minor version tag (e.g., v4.1 -> v4.1.x)
    #[arg(long)]
    update_minor_tag: bool,

    /// Generate and maintain a CHANGELOG.md file
    #[arg(long)]
    changelog: bool,

    /// Output format
    #[arg(long, value_enum, default_value_t = Output::Text)]
    output: Output,
}

#[derive(ClapArgs, Debug)]
struct PreviewArgs {
    #[command(flatten)]
    shared: SharedConfigArgs,

    /// Output format (mutually exclusive with --field)
    #[arg(long, value_enum, default_value_t = Output::Text, conflicts_with = "field")]
    output: Output,

    /// Print a single machine-readable field to stdout with no extra output
    #[arg(long, value_enum, conflicts_with = "output")]
    field: Option<PreviewField>,

    /// Suppress commit list output
    #[arg(short, long)]
    quiet: bool,
}

struct Baseline {
    current_version: versioner::Version,
    last_tag: Option<String>,
    bump_base: versioner::Version,
}

fn load_config(shared: &SharedConfigArgs, bump: Option<&BumpArgs>) -> BumperResult<Config> {
    let mut config = Config::load();

    if let Some(preset) = &shared.preset {
        config.preset = preset.clone();
    }
    if let Some(package_files) = &shared.package_files {
        config.package_files = package_files.split(',').map(|s| s.to_string()).collect();
    } else if config.package_files.is_empty() {
        config.package_files = match config.preset.as_str() {
            "rust" => vec!["Cargo.toml".to_string()],
            "node" => vec!["package.json".to_string()],
            "python" => vec!["pyproject.toml".to_string()],
            "git" => vec![],
            _ => vec!["package.json".to_string()],
        };
    }
    if let Some(tag_prefix) = &shared.tag_prefix {
        config.tag_prefix = tag_prefix.clone();
    }
    if let Some(commit_prefix) = &shared.commit_prefix {
        config.commit_prefix = commit_prefix.clone();
    }
    if let Some(git_user_name) = &shared.git_user_name {
        config.git_user_name = Some(git_user_name.clone());
    }
    if let Some(git_user_email) = &shared.git_user_email {
        config.git_user_email = Some(git_user_email.clone());
    }
    if shared.allow_major_on_zero {
        config.allow_major_on_zero = true;
    }

    if let Some(args) = bump {
        if args.push {
            config.push = true;
        }
        if args.force_push {
            config.force_push = true;
        }
        if args.tag {
            config.tag = true;
        }
        if args.release_notes {
            config.release_notes = true;
        }
        if args.update_major_tag {
            config.update_major_tag = true;
        }
        if args.update_minor_tag {
            config.update_minor_tag = true;
        }
        if args.changelog {
            config.changelog = true;
        }
        if config.force_push && args.git_branch.is_empty() {
            return Err(BumperError::InvalidConfig(
                "--force-push requires --git-branch to be set. \
                 Use --git-branch <NAME> to specify the named branch to force-push."
                    .to_string(),
            ));
        }
    }

    Ok(config)
}

fn resolve_baseline(
    config: &Config,
    strategy: &dyn strategy::Strategy,
    initial_version_arg: Option<&str>,
    sync_if_behind: bool,
    silent: bool,
) -> BumperResult<Baseline> {
    let mut current_version = strategy.get_current_version()?;
    log(&format!("Current version: {}", current_version), silent);

    let last_tag = git::get_last_tag(&config.tag_prefix)?;
    log(
        &format!("Last tag: {}", last_tag.as_deref().unwrap_or("none")),
        silent,
    );

    let initial_version = if let Some(ver_str) = initial_version_arg {
        let ver = versioner::Version::parse(ver_str)
            .map_err(|_| BumperError::InvalidVersion(ver_str.to_string()))?;
        if let Some(ref tag) = last_tag {
            return Err(BumperError::InvalidConfig(format!(
                "A tag ({tag}) is already reachable from HEAD. \
                 --initial-version is only for repos with no previous tags. \
                 Use `grubble bump --version` instead."
            )));
        }
        Some(ver)
    } else {
        None
    };

    let last_tag_version = git::get_last_tag_version(config)?;

    if sync_if_behind {
        if let Some(tag_ver) = last_tag_version {
            if config.preset != "git" {
                if current_version > tag_ver {
                    let file_path = config
                        .package_files
                        .first()
                        .map(String::as_str)
                        .unwrap_or("(unknown)");
                    return Err(BumperError::InvalidConfig(format!(
                        "package version {} (in {}) is ahead of latest tag {}{}. \
                         Refusing to bump.\n\n\
                         To fix, align the file and tag. Either:\n  - revert {} to match the latest tag, or\n  - create the missing tag: git tag {}{} && git push origin {}{}",
                        current_version,
                        file_path,
                        config.tag_prefix,
                        tag_ver,
                        file_path,
                        config.tag_prefix,
                        current_version,
                        config.tag_prefix,
                        current_version
                    )));
                }
                if current_version < tag_ver {
                    log(
                        &format!(
                            "Package version {} is behind latest tag version {}, syncing...",
                            current_version, tag_ver
                        ),
                        silent,
                    );
                    let updated_files = strategy.update_files(&tag_ver)?;
                    if !updated_files.is_empty() {
                        git::commit_changes(
                            &format!("{}{}", config.tag_prefix, tag_ver),
                            &updated_files,
                            "chore: sync package version",
                        )?;
                        log(&format!("Synced package to version {}", tag_ver), silent);
                    }
                    current_version = tag_ver;
                }
            }
        }
    }

    let bump_base = if let Some(init) = initial_version {
        init
    } else if last_tag.is_some() {
        current_version.clone()
    } else {
        versioner::Version::new(0, 0, 0)
    };

    Ok(Baseline {
        current_version,
        last_tag,
        bump_base,
    })
}

fn log(msg: &str, silent: bool) {
    if !silent {
        eprintln!("{}", msg);
    }
}

fn warn_floating_v0_tag(config: &Config, bump_base: &versioner::Version, silent: bool) {
    if config.update_major_tag && bump_base.major == 0 && !config.allow_major_on_zero {
        log(
            &format!(
                "Warning: updateMajorTag is enabled on {} (0.x.x) while allowMajorOnZero is false. \
                 The floating {}0 tag will move across breaking changes. Consider disabling \
                 updateMajorTag or pinning exact versions until 1.0.0.",
                bump_base, config.tag_prefix
            ),
            silent,
        );
    }
}

fn build_release_notes(config: &Config, commits: &[String]) -> Option<String> {
    if config.release_notes && !commits.is_empty() {
        Some(
            commits
                .iter()
                .map(|c| format!("- {}", c))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_release(
    target_version: &versioner::Version,
    previous_version: &versioner::Version,
    commits: &[String],
    bump: BumpType,
    detected_bump: BumpType,
    config: &Config,
    strategy: &dyn strategy::Strategy,
    git_branch: &str,
    release_notes_message: Option<&str>,
    output: Output,
) -> BumperResult<()> {
    let updated_files = strategy.update_files(target_version)?;
    log(&format!("Updated to {}", target_version), false);

    let mut all_updated_files = updated_files.clone();
    if config.changelog && !commits.is_empty() {
        changelog::generate_changelog_entry(target_version, commits, bump)?;
        log("Updated CHANGELOG.md", false);
        all_updated_files.push("CHANGELOG.md".to_string());
    }

    if !all_updated_files.is_empty() {
        git::commit_changes(
            &target_version.to_string(),
            &all_updated_files,
            &config.commit_prefix,
        )?;
    }

    if config.tag {
        git::create_tag(
            &target_version.to_string(),
            &config.tag_prefix,
            release_notes_message,
        )?;

        if config.update_major_tag || config.update_minor_tag {
            git::update_movable_tags(
                target_version,
                &config.tag_prefix,
                config.update_major_tag,
                config.update_minor_tag,
            )?;
        }
    }

    if config.push {
        if config.force_push {
            git::push_branch(git_branch, true)?;
        } else if !git_branch.is_empty() {
            git::push_branch(git_branch, false)?;
        } else if config.update_major_tag || config.update_minor_tag {
            git::push_with_force_tags("")?;
        } else {
            git::push("")?;
        }
        let mut actions = vec!["Pushed changes"];
        if config.tag {
            actions.push("and tags");
        }
        log(&format!("{}.", actions.join(" ")), false);
    } else if !all_updated_files.is_empty() || config.tag {
        let mut actions = vec!["Committed"];
        if config.tag {
            actions.push("and tagged");
        }
        log(&format!("{} locally.", actions.join(" ")), false);
    }

    if output == Output::Json {
        let json = serde_json::json!({
            "version": target_version.to_string(),
            "previous_version": previous_version.to_string(),
            "bump_type": bump.as_str(),
            "detected_bump_type": detected_bump.as_str(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&json).expect("failed to serialize JSON output")
        );
    }

    Ok(())
}

fn run_bump(args: BumpArgs) -> BumperResult<ExitCode> {
    let config = load_config(&args.shared, Some(&args))?;

    if config.release_notes && !config.tag {
        log(
            "Warning: --release-notes requires --tag to be effective.",
            false,
        );
    }

    git::set_identity(
        config.git_user_name.as_deref(),
        config.git_user_email.as_deref(),
    );

    let strategy = load_strategy(&config);

    // Explicit version promotion path: skips bump calculation and file/tag sync.
    if let Some(ref target_version_str) = args.release_version {
        let target_version = versioner::Version::parse(target_version_str)
            .map_err(|_| BumperError::InvalidVersion(target_version_str.clone()))?;
        let previous_version = strategy.get_current_version()?;
        let last_tag = git::get_last_tag(&config.tag_prefix)?;
        let commits = git::get_commits_since_tag(last_tag.as_deref())?;
        let release_notes_message = build_release_notes(&config, &commits);

        execute_release(
            &target_version,
            &previous_version,
            &commits,
            BumpType::None,
            BumpType::None,
            &config,
            strategy.as_ref(),
            &args.git_branch,
            release_notes_message.as_deref(),
            args.output,
        )?;

        return Ok(ExitCode::Ok);
    }

    let baseline = resolve_baseline(
        &config,
        strategy.as_ref(),
        args.shared.initial_version.as_deref(),
        true,
        false,
    )?;

    warn_floating_v0_tag(&config, &baseline.bump_base, false);

    let commits = git::get_commits_since_tag(baseline.last_tag.as_deref())?;

    if !args.quiet {
        log("Commits to analyse:", false);
        for commit in &commits {
            log(&format!("  - {}", commit), false);
        }
    }

    if commits.is_empty() {
        log("No commits since last tag.", false);
        return Ok(ExitCode::NoBump);
    }

    let analysis = analyse_commits(&commits, &config);
    let detected = analysis.bump;
    let effective = effective_bump(detected, &baseline.bump_base, config.allow_major_on_zero);

    if detected == BumpType::Major && effective == BumpType::Minor {
        log(
            "Initial development (0.x.x): clamping detected MAJOR bump to MINOR (set allowMajorOnZero: true or --allow-major-on-zero to promote to 1.0.0).",
            false,
        );
    }

    log(
        &format!("Version bump: {}", effective.as_str().to_uppercase()),
        false,
    );

    if effective == BumpType::None {
        log("No version bump required.", false);
        return Ok(ExitCode::NoBump);
    }

    log("Triggering commits:", false);
    for commit in &analysis.triggering_commits {
        log(&format!("  - {}", commit), false);
    }

    if !analysis.unknown_commits.is_empty() {
        log("Warning: The following commits have unknown or unconfigured types and did not trigger a version bump:", false);
        for commit in &analysis.unknown_commits {
            log(&format!("  - {}", commit), false);
        }
        log(
            "Consider configuring these types in .versionrc.json or using standard Conventional Commits types.",
            false,
        );
    }

    let new_version = baseline.bump_base.bump(effective);
    let release_notes_message = build_release_notes(&config, &commits);

    execute_release(
        &new_version,
        &baseline.bump_base,
        &commits,
        effective,
        detected,
        &config,
        strategy.as_ref(),
        &args.git_branch,
        release_notes_message.as_deref(),
        args.output,
    )?;

    Ok(ExitCode::Ok)
}

fn run_preview(args: PreviewArgs) -> BumperResult<()> {
    let config = load_config(&args.shared, None)?;
    let silent = args.field.is_some();
    let strategy = load_strategy(&config);

    let baseline = resolve_baseline(
        &config,
        strategy.as_ref(),
        args.shared.initial_version.as_deref(),
        false,
        silent,
    )?;

    warn_floating_v0_tag(&config, &baseline.bump_base, silent);

    let commits = git::get_commits_since_tag(baseline.last_tag.as_deref())?;

    if !args.quiet && !silent {
        log("Commits to analyse:", false);
        for commit in &commits {
            log(&format!("  - {}", commit), false);
        }
    }

    let analysis = analyse_commits(&commits, &config);
    let detected = analysis.bump;
    let effective = effective_bump(detected, &baseline.bump_base, config.allow_major_on_zero);
    let new_version = baseline.bump_base.bump(effective);

    if detected == BumpType::Major && effective == BumpType::Minor {
        log(
            "Initial development (0.x.x): clamping detected MAJOR bump to MINOR (set allowMajorOnZero: true or --allow-major-on-zero to promote to 1.0.0).",
            silent,
        );
    }

    if let Some(field) = args.field {
        match field {
            PreviewField::Version => println!("{}", new_version),
            PreviewField::BumpType => println!("{}", effective.as_str()),
        }
        return Ok(());
    }

    if args.output == Output::Json {
        let json = serde_json::json!({
            "version": new_version.to_string(),
            "previous_version": baseline.bump_base.to_string(),
            "bump_type": effective.as_str(),
            "detected_bump_type": detected.as_str(),
            "preset": config.preset,
            "triggering_commits": analysis.triggering_commits,
            "unknown_commits": analysis.unknown_commits,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&json).expect("failed to serialize preview JSON output")
        );
        return Ok(());
    }

    if effective == BumpType::None {
        log("No version bump required.", false);
        println!("{}", baseline.bump_base);
    } else {
        log(
            &format!("Version bump: {}", effective.as_str().to_uppercase()),
            false,
        );
        if detected != effective {
            log(
                &format!("Detected bump: {}", detected.as_str().to_uppercase()),
                false,
            );
        }
        log(
            &format!("Next version: {} -> {}", baseline.bump_base, new_version),
            false,
        );
        println!("{}", new_version);
    }

    // Keep baseline.current_version used consistently in logs above.
    let _ = baseline.current_version;

    Ok(())
}

fn run() -> BumperResult<ExitCode> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Bump(args) => run_bump(args),
        Commands::Preview(args) => {
            run_preview(args)?;
            Ok(ExitCode::Ok)
        }
        Commands::ReleaseFromPr { pr_number, output } => {
            run_release(pr_number, output)?;
            Ok(ExitCode::Ok)
        }
        Commands::Changelog {
            command: ChangelogCommand::Latest,
        } => {
            let entry = changelog::read_latest_changelog_entry()?;
            if !entry.is_empty() {
                println!("{}", entry);
            }
            Ok(ExitCode::Ok)
        }
        Commands::Config {
            command: ConfigCommand::Validate,
        } => {
            Config::load_strict()?;
            println!("Configuration is valid");
            Ok(ExitCode::Ok)
        }
    }
}

fn main() {
    match run() {
        Ok(ExitCode::Ok) => process::exit(0),
        Ok(ExitCode::NoBump) => process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}

/// Parses a release branch name like `release/v5.2.1` into a `Version`.
/// Returns `None` if the branch name does not match the expected pattern.
fn parse_release_branch(branch: &str) -> Option<versioner::Version> {
    let version_str = branch.strip_prefix("release/").unwrap_or(branch);
    let prefix = "v";
    let stripped = version_str.strip_prefix(prefix).unwrap_or(version_str);
    versioner::Version::parse(stripped).ok()
}

/// Resolves a merged release PR to a tag specification via the GitHub API.
/// Emits either JSON (when output is `Output::Json`) or human-readable text.
fn run_release(pr_number: u32, output: Output) -> BumperResult<()> {
    use std::process::Command;

    let token = std::env::var("GH_TOKEN")
        .ok()
        .or_else(|| std::env::var("GITHUB_TOKEN").ok())
        .ok_or_else(|| {
            BumperError::InvalidConfig(
                "release-from-pr requires GH_TOKEN or GITHUB_TOKEN in the environment".to_string(),
            )
        })?;

    let output_json = Command::new("gh")
        .args([
            "api",
            "--method",
            "GET",
            &format!("/repos/{{owner}}/{{repo}}/pulls/{}", pr_number),
        ])
        .env("GH_TOKEN", &token)
        .output()
        .map_err(|e| BumperError::GitError(format!("Failed to invoke gh CLI: {}", e)))?;

    if !output_json.status.success() {
        let stderr = String::from_utf8_lossy(&output_json.stderr);
        return Err(BumperError::InvalidConfig(format!(
            "gh api failed: {}",
            stderr.trim()
        )));
    }

    let pr: serde_json::Value = serde_json::from_slice(&output_json.stdout)
        .map_err(|e| BumperError::InvalidConfig(format!("Failed to parse PR JSON: {}", e)))?;

    let merged = pr.get("merged").and_then(|v| v.as_bool()).unwrap_or(false);
    if !merged {
        return Err(BumperError::InvalidConfig(format!(
            "PR #{} is not merged",
            pr_number
        )));
    }

    let head_ref = pr
        .get("head")
        .and_then(|h| h.get("ref"))
        .and_then(|r| r.as_str())
        .ok_or_else(|| BumperError::InvalidConfig(format!("PR #{} has no head.ref", pr_number)))?;

    let version = parse_release_branch(head_ref).ok_or_else(|| {
        BumperError::InvalidConfig(format!(
            "PR #{} head branch '{}' does not match release/v<semver>",
            pr_number, head_ref
        ))
    })?;

    let merge_commit_sha = pr
        .get("merge_commit_sha")
        .and_then(|s| s.as_str())
        .ok_or_else(|| {
            BumperError::InvalidConfig(format!("PR #{} has no merge_commit_sha", pr_number))
        })?;

    let title = pr
        .get("title")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    let body = pr
        .get("body")
        .and_then(|b| b.as_str())
        .unwrap_or("")
        .to_string();
    let tag_name = format!("v{}", version);
    let major_tag_name = format!("v{}", version.major);

    if output == Output::Json {
        let json = serde_json::json!({
            "version": version.to_string(),
            "tag_name": tag_name,
            "major_tag_name": major_tag_name,
            "merge_commit_sha": merge_commit_sha,
            "title": title,
            "body": body,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&json).expect("failed to serialize release JSON output")
        );
    } else {
        println!("version:        {}", version);
        println!("tag_name:      {}", tag_name);
        println!("major_tag:     {}", major_tag_name);
        println!("merge_commit:  {}", merge_commit_sha);
        println!("title:         {}", title);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_release_branch_with_prefix() {
        let v = parse_release_branch("release/v5.2.1").unwrap();
        assert_eq!(v.to_string(), "5.2.1");
    }

    #[test]
    fn parse_release_branch_without_prefix() {
        let v = parse_release_branch("v5.2.1").unwrap();
        assert_eq!(v.to_string(), "5.2.1");
    }

    #[test]
    fn parse_release_branch_bare_version() {
        let v = parse_release_branch("5.2.1").unwrap();
        assert_eq!(v.to_string(), "5.2.1");
    }

    #[test]
    fn parse_release_branch_invalid() {
        assert!(parse_release_branch("feature-x").is_none());
        assert!(parse_release_branch("release/v").is_none());
        assert!(parse_release_branch("").is_none());
    }

    #[test]
    fn cli_version_and_bump_version_flag_coexist() {
        let cli = Cli::try_parse_from(["grubble", "bump", "--version", "1.0.0"]).unwrap();
        match cli.command {
            Commands::Bump(args) => assert_eq!(args.release_version.as_deref(), Some("1.0.0")),
            _ => panic!("expected Bump subcommand"),
        }
        assert!(Cli::try_parse_from(["grubble", "--bump-type"]).is_err());
        assert!(Cli::try_parse_from(["grubble", "--dry-run"]).is_err());
        assert!(Cli::try_parse_from(["grubble", "--release-version", "1.0.0"]).is_err());
    }
}
