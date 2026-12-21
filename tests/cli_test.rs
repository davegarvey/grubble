use std::process::Command;
use tempfile::TempDir;

fn get_grubble_bin() -> String {
    // Prefer local build over globally installed grubble
    let cargo_target = std::env::var("CARGO_MANIFEST_DIR")
        .ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap())
        .join("target")
        .join("debug")
        .join("grubble");

    if cargo_target.exists() {
        return cargo_target.to_string_lossy().to_string();
    }

    // Try release
    let cargo_target_release = std::env::var("CARGO_MANIFEST_DIR")
        .ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap())
        .join("target")
        .join("release")
        .join("grubble");

    if cargo_target_release.exists() {
        return cargo_target_release.to_string_lossy().to_string();
    }

    // Fall back to PATH
    if let Ok(output) = Command::new("which").arg("grubble").output() {
        if output.status.success() {
            return String::from_utf8_lossy(&output.stdout).trim().to_string();
        }
    }

    panic!("Could not find grubble binary. Build with 'cargo build' first.");
}

#[test]
fn test_version_flags() {
    for flag in ["--version", "-V"] {
        let output = Command::new(get_grubble_bin())
            .arg(flag)
            .output()
            .expect("Failed to run grubble");

        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            stdout.trim(),
            format!("grubble {}", env!("CARGO_PKG_VERSION"))
        );
    }
}

fn setup_test_repo() -> (TempDir, Command) {
    let temp_dir = TempDir::new().unwrap();

    // Initialize git repo
    Command::new("git")
        .args(["init"])
        .current_dir(&temp_dir)
        .output()
        .expect("Failed to init git");

    Command::new("git")
        .args(["config", "user.email", "test@test.com"])
        .current_dir(&temp_dir)
        .output()
        .expect("Failed to set git email");

    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(&temp_dir)
        .output()
        .expect("Failed to set git name");

    // Create initial commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "chore: initial commit"])
        .current_dir(&temp_dir)
        .output()
        .expect("Failed to create initial commit");

    // Create initial tag
    Command::new("git")
        .args(["tag", "v1.0.0"])
        .current_dir(&temp_dir)
        .output()
        .expect("Failed to create tag");

    let mut cmd = Command::new(get_grubble_bin());
    cmd.current_dir(&temp_dir);

    (temp_dir, cmd)
}

#[test]
fn test_bump_type_no_commits() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "none");
}

#[test]
fn test_bump_type_patch() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "patch");
}

#[test]
fn test_bump_type_minor() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a feat commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add new feature"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "minor");
}

#[test]
fn test_bump_type_major() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a breaking change commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat!: breaking change"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create breaking commit");

    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "major");
}

#[test]
fn test_bump_type_no_tag_scans_all_commits() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so there's no tag reachable from HEAD
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // Add a feat commit — scans all history and returns minor
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add new feature"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "minor");
}

#[test]
fn test_initial_version_bump_type_patch() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so no tag is reachable from HEAD
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.args([
        "preview",
        "--initial-version",
        "0.1.0",
        "--field",
        "bump-type",
    ]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "patch");
}

#[test]
fn test_initial_version_bump_type_minor() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so no tag is reachable from HEAD
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // Add a feat commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add new feature"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args([
        "preview",
        "--initial-version",
        "0.2.0",
        "--field",
        "bump-type",
    ]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "minor");
}

#[test]
fn test_initial_version_normal_bump_creates_tag() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so no tag is reachable from HEAD
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.args(["bump", "--initial-version", "0.1.0", "--tag"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());

    // Check the tag was created
    let tags_output = Command::new("git")
        .args(["tag", "-l"])
        .current_dir(&dir)
        .output()
        .expect("Failed to list tags");

    let tags = String::from_utf8_lossy(&tags_output.stdout);
    // v1.0.0 was deleted; v0.1.1 is the new tag (0.1.0 + patch bump)
    assert!(
        tags.contains("v0.1.1"),
        "expected v0.1.1 tag, got: {}",
        tags
    );
}

#[test]
fn test_initial_version_errors_when_tag_exists() {
    let (_dir, mut cmd) = setup_test_repo();

    // Tag v1.0.0 exists (from setup_test_repo)
    cmd.args([
        "preview",
        "--initial-version",
        "0.1.0",
        "--field",
        "bump-type",
    ]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("v1.0.0"));
    assert!(stderr.contains("bump --version"));
}

#[test]
fn test_initial_version_with_raw() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so no tag is reachable from HEAD
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // Add a feat commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add feature"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args([
        "preview",
        "--initial-version",
        "0.1.0",
        "--field",
        "version",
    ]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "0.2.0");
}

#[test]
fn test_initial_version_invalid_semver() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.args([
        "preview",
        "--initial-version",
        "not-a-version",
        "--field",
        "bump-type",
    ]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Invalid version format"));
}

#[test]
fn test_no_tag_proceeds_normally() {
    let (dir, mut cmd) = setup_test_repo();

    // Delete the tag so no tag is reachable
    Command::new("git")
        .args(["tag", "-d", "v1.0.0"])
        .current_dir(&dir)
        .output()
        .expect("Failed to delete tag");

    // No --initial-version, no tag — grubble scans all commits, bumps from 0.0.0
    cmd.args(["preview", "--field", "bump-type"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Only a chore: init commit exists — no bump triggered
    assert_eq!(stdout.trim(), "none");
}

#[test]
fn test_dry_run_no_bump_exit_code() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.arg("preview");
    let output = cmd.output().expect("Failed to run grubble");

    // Exit code 0 when no bump needed (success is no-op)
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn test_dry_run_bump_needed_exit_code() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("preview");
    let output = cmd.output().expect("Failed to run grubble");

    // Exit code 0 when bump is needed
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn test_dry_run_does_not_modify_files() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    // Create a Cargo.toml to check it doesn't get modified
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"1.0.0\"\n",
    )
    .unwrap();

    cmd.arg("preview");
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));

    // Check Cargo.toml was NOT modified
    let cargo_content = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(cargo_content.contains("version = \"1.0.0\""));
}

#[test]
fn test_dry_run_does_not_create_tags() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("preview");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));

    // Check no new tag was created
    let tags_output = Command::new("git")
        .args(["tag", "-l"])
        .current_dir(&dir)
        .output()
        .expect("Failed to list tags");

    let tags = String::from_utf8_lossy(&tags_output.stdout);
    assert_eq!(tags.trim(), "v1.0.0"); // Only the original tag
}

#[test]
fn test_dry_run_verbose_output() {
    let (dir, mut cmd) = setup_test_repo();

    // Add commits
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add feature"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.arg("preview");
    let output = cmd.output().expect("Failed to run grubble");

    // Log messages now go to stderr so stdout stays clean for --output json
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Current version"));
    assert!(stderr.contains("Version bump"));
}

#[test]
fn test_normal_run_no_bump_exit_code() {
    // setup_test_repo already has a v1.0.0 tag and no further commits
    let (_dir, mut cmd) = setup_test_repo();

    // Default preset is git; no commits since v1.0.0 -> no bump needed
    cmd.arg("bump");
    let output = cmd.output().expect("Failed to run grubble");

    // v5 contract: success (including no-op) exits 0
    assert_eq!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Should NOT contain "Error:" prefix on success
    assert!(!stderr.starts_with("Error:"));
}

#[test]
fn test_raw_no_further_bump_exit_code() {
    let (dir, mut cmd) = setup_test_repo();

    // Cargo.toml present so rust preset can resolve a version
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"1.0.0\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    // v5 contract: --raw exits 0 when a version is produced
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "1.0.0");
}

#[test]
fn test_error_exit_code() {
    let (dir, mut cmd) = setup_test_repo();

    // No Cargo.toml and no package.json anywhere; rust preset must fail
    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("rust");
    // Avoid the "syncing package version" path; just request a bump that requires reading Cargo.toml
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    let output = cmd.output().expect("Failed to run grubble");

    // v5 contract: errors exit non-zero
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Error:"),
        "expected error on stderr, got: {}",
        stderr
    );
}

#[test]
fn test_raw_with_rust_preset_reads_cargo_toml() {
    let (dir, mut cmd) = setup_test_repo();

    // Create Cargo.toml with a version that does NOT match the git tag
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    // --raw --preset rust must read from Cargo.toml, not the v1.0.0 git tag
    assert_eq!(stdout.trim(), "0.1.0");
}

#[test]
fn test_raw_with_node_preset_reads_package_json() {
    let (dir, mut cmd) = setup_test_repo();

    // Create package.json with a version that does NOT match the git tag
    std::fs::write(
        dir.path().join("package.json"),
        "{\"name\": \"demo\", \"version\": \"2.3.4\"}\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("node");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    // --raw --preset node must read from package.json, not the v1.0.0 git tag
    assert_eq!(stdout.trim(), "2.3.4");
}

#[test]
fn test_node_preset_preserves_key_order_and_updates_lockfile_root() {
    let (dir, mut cmd) = setup_test_repo();

    // Keys deliberately out of alphabetical order
    let package_json = "{\n  \"name\": \"demo\",\n  \"version\": \"1.0.0\",\n  \"private\": true,\n  \"dependencies\": {\n    \"zod\": \"^3.0.0\",\n    \"axios\": \"^1.0.0\"\n  }\n}\n";
    let package_lock = "{\n  \"name\": \"demo\",\n  \"version\": \"1.0.0\",\n  \"lockfileVersion\": 3,\n  \"requires\": true,\n  \"packages\": {\n    \"\": {\n      \"name\": \"demo\",\n      \"version\": \"1.0.0\",\n      \"dependencies\": {\n        \"zod\": \"^3.0.0\",\n        \"axios\": \"^1.0.0\"\n      }\n    },\n    \"node_modules/zod\": {\n      \"version\": \"3.0.0\"\n    }\n  }\n}\n";
    std::fs::write(dir.path().join("package.json"), package_json).unwrap();
    std::fs::write(dir.path().join("package-lock.json"), package_lock).unwrap();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add thing"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("node");
    cmd.arg("--package-files");
    cmd.arg("package.json,package-lock.json");
    let output = cmd.output().expect("Failed to run grubble");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Only the version fields may change; nested dependency versions must not
    let package_after = std::fs::read_to_string(dir.path().join("package.json")).unwrap();
    assert_eq!(
        package_after,
        package_json.replacen("\"version\": \"1.0.0\"", "\"version\": \"1.1.0\"", 1)
    );

    let lock_after = std::fs::read_to_string(dir.path().join("package-lock.json")).unwrap();
    assert_eq!(
        lock_after,
        package_lock.replace("\"version\": \"1.0.0\"", "\"version\": \"1.1.0\"")
    );
}

#[test]
fn test_node_preset_preserves_tab_indent_and_crlf() {
    let (dir, mut cmd) = setup_test_repo();

    let package_json =
        "{\r\n\t\"name\": \"demo\",\r\n\t\"version\": \"1.0.0\",\r\n\t\"private\": true\r\n}\r\n";
    std::fs::write(dir.path().join("package.json"), package_json).unwrap();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("node");
    let output = cmd.output().expect("Failed to run grubble");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let package_after = std::fs::read_to_string(dir.path().join("package.json")).unwrap();
    assert_eq!(package_after, package_json.replace("1.0.0", "1.0.1"));
}

#[test]
fn test_raw_with_git_preset_unchanged() {
    // Regression guard: --raw --preset git must still read from git tags
    let (_dir, mut cmd) = setup_test_repo();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("git");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "1.0.0");
}

#[test]
fn test_bump_type_json_output() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a feat commit
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add thing"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args(["preview", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.trim();
    let parsed: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("stdout is not valid JSON '{}': {}", stdout, e));

    assert_eq!(parsed["bump_type"], "minor");
    assert_eq!(parsed["detected_bump_type"], "minor");
    assert!(parsed["previous_version"].is_string());
    assert!(parsed["triggering_commits"].is_array());
    assert!(parsed["unknown_commits"].is_array());
}

#[test]
fn test_raw_json_output() {
    let (dir, mut cmd) = setup_test_repo();

    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"1.0.0\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--preset", "rust", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.trim();
    let parsed: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("stdout is not valid JSON '{}': {}", stdout, e));

    assert_eq!(parsed["version"], "1.0.0");
    assert_eq!(parsed["preset"], "rust");
}

#[test]
fn test_json_output_invalid_with_dry_run() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.args(["preview", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    // preview --output json always emits a valid JSON payload even with no bump.
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("stdout is not valid JSON '{}': {}", stdout, e));
    assert_eq!(parsed["bump_type"], "none");
    assert_eq!(parsed["detected_bump_type"], "none");
    assert_eq!(parsed["version"], "1.0.0");
    assert_eq!(parsed["previous_version"], "1.0.0");
}

#[test]
fn test_json_output_normal_run_no_bump() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.args(["bump", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    // No commits since tag, so no bump. Exit 0, no JSON output.
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.is_empty(),
        "expected no JSON output for no-bump, got: {}",
        stdout
    );
}

#[test]
fn test_json_output_normal_run_reports_previous_version_and_bump_type() {
    let (dir, mut cmd) = setup_test_repo();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: add thing"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.args(["bump", "--tag", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.trim();
    let parsed: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("stdout is not valid JSON '{}': {}", stdout, e));

    assert_eq!(parsed["version"], "1.1.0");
    assert_eq!(parsed["previous_version"], "1.0.0");
    assert_eq!(parsed["bump_type"], "minor");
}

#[test]
fn test_raw_json_output_reports_previous_version_and_bump_type() {
    let (dir, mut cmd) = setup_test_repo();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: repair thing"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.args(["preview", "--output", "json"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.trim();
    let parsed: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("stdout is not valid JSON '{}': {}", stdout, e));

    assert_eq!(parsed["version"], "1.0.1");
    assert_eq!(parsed["previous_version"], "1.0.0");
    assert_eq!(parsed["bump_type"], "patch");
    assert_eq!(parsed["preset"], "git");
}

#[test]
fn test_file_ahead_of_tag_fails() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit so a bump would otherwise be triggered
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    // Cargo.toml is AHEAD of the v1.0.0 tag — this is the v5.0.0 → v6.0.0 incident state
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"5.0.0\"\n",
    )
    .unwrap();

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    // Must fail (not silently use the file version as the bump base)
    assert_ne!(output.status.code(), Some(0));

    let stderr = String::from_utf8_lossy(&output.stderr);
    // Error message must name both values and reference a fix path
    assert!(
        stderr.contains("5.0.0"),
        "expected file version in error, got: {}",
        stderr
    );
    assert!(
        stderr.contains("1.0.0"),
        "expected tag version in error, got: {}",
        stderr
    );
    assert!(
        stderr.contains("revert") || stderr.contains("tag"),
        "expected fix-path keyword in error, got: {}",
        stderr
    );
}

#[test]
fn test_file_behind_tag_syncs() {
    // Regression guard: the existing sync-up behavior must still work
    let (dir, mut cmd) = setup_test_repo();

    // Cargo.toml is BEHIND the v1.0.0 tag — should sync up
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"0.5.0\"\n",
    )
    .unwrap();

    // Add a fix commit so the bump step actually runs
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    // Sync-up must succeed; the file is then bumped from the tag version
    assert_eq!(output.status.code(), Some(0));

    // After the run, the file should have been synced to 1.0.0 then bumped to 1.0.1
    let cargo_content = std::fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(
        cargo_content.contains("1.0.1"),
        "expected file synced+bumped to 1.0.1, got: {}",
        cargo_content
    );
}

#[test]
fn test_file_ahead_of_tag_succeeds_in_raw_mode() {
    // --raw is read-only; the bump-base check must NOT fire even when
    // the file is ahead of the tag (otherwise --raw would be hostile)
    let (dir, mut cmd) = setup_test_repo();

    // Cargo.toml ahead of tag
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = \"5.0.0\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("rust");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "5.0.0");
}

#[test]
fn test_raw_with_python_preset_reads_pyproject_toml() {
    let (dir, mut cmd) = setup_test_repo();

    // PEP 621 layout — version does NOT match the git tag
    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("python");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    // --raw --preset python must read from pyproject.toml, not the v1.0.0 git tag
    assert_eq!(stdout.trim(), "0.1.0");
}

#[test]
fn test_raw_with_python_preset_reads_version_constant() {
    let (dir, mut cmd) = setup_test_repo();

    // pyproject.toml with no version field + a __version__ constant in a module
    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nname = \"demo\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("demo.py"),
        "__version__ = \"2.3.4\"\nVERSION = \"0.0.1\"\n",
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    cmd.arg("--preset");
    cmd.arg("python");
    cmd.arg("--package-files");
    cmd.arg("pyproject.toml,demo.py");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Falls back to the __version__ constant (preferred over VERSION)
    assert_eq!(stdout.trim(), "2.3.4");
}

#[test]
fn test_raw_with_python_preset_reads_configured_package_files_array() {
    let (dir, mut cmd) = setup_test_repo();

    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nname = \"demo\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("agentflow")).unwrap();
    std::fs::write(
        dir.path().join("agentflow/main.py"),
        "__version__ = \"2.3.4\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join(".versionrc.json"),
        r#"{
            "preset": "python",
            "packageFiles": ["pyproject.toml", "agentflow/main.py"]
        }"#,
    )
    .unwrap();

    cmd.args(["preview", "--field", "version"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "2.3.4");
}

#[test]
fn test_validate_config_reports_invalid_json() {
    let (dir, mut cmd) = setup_test_repo();

    std::fs::write(
        dir.path().join(".versionrc.json"),
        "{\"packageFiles\": \"main.py\"}",
    )
    .unwrap();

    cmd.args(["config", "validate"]);
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(".versionrc.json") && stderr.contains("expected a sequence"),
        "expected config parse details, got: {}",
        stderr
    );
}

#[test]
fn test_python_preset_bumps_pyproject_and_constant() {
    let (dir, mut cmd) = setup_test_repo();

    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nname = \"demo\"\nversion = \"1.0.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("demo.py"),
        "VERSION = \"1.0.0\"\n__version__ = \"1.0.0\"\n",
    )
    .unwrap();

    // Add a fix commit so the bump step actually runs
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: resolve bug"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("python");
    cmd.arg("--package-files");
    cmd.arg("pyproject.toml,demo.py");
    cmd.arg("--tag");
    let output = cmd.output().expect("Failed to run grubble");

    assert_eq!(output.status.code(), Some(0));

    // Both the PEP 621 field and both constant styles must be bumped
    let pyproject = std::fs::read_to_string(dir.path().join("pyproject.toml")).unwrap();
    assert!(
        pyproject.contains("version = \"1.0.1\""),
        "expected pyproject.toml bumped to 1.0.1, got: {}",
        pyproject
    );
    let module = std::fs::read_to_string(dir.path().join("demo.py")).unwrap();
    assert!(
        module.contains("VERSION = \"1.0.1\"") && module.contains("__version__ = \"1.0.1\""),
        "expected constants bumped to 1.0.1, got: {}",
        module
    );

    // Tag created and bump commit uses the standard prefix
    let tags_output = Command::new("git")
        .args(["tag", "-l"])
        .current_dir(&dir)
        .output()
        .expect("Failed to list tags");
    let tags = String::from_utf8_lossy(&tags_output.stdout);
    assert!(
        tags.contains("v1.0.1"),
        "expected v1.0.1 tag, got: {}",
        tags
    );

    let log_output = Command::new("git")
        .args(["log", "--oneline", "-1"])
        .current_dir(&dir)
        .output()
        .expect("Failed to read git log");
    let log = String::from_utf8_lossy(&log_output.stdout);
    assert!(
        log.contains("chore: bump version to 1.0.1"),
        "expected standard bump commit message, got: {}",
        log
    );
}

#[test]
fn test_python_file_behind_tag_syncs() {
    // The sync-to-tag path must apply to the python preset like rust/node
    let (dir, mut cmd) = setup_test_repo();

    // pyproject.toml is BEHIND the v1.0.0 tag — should sync up
    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nversion = \"0.5.0\"\n",
    )
    .unwrap();

    // Add a fix commit so the bump step actually runs
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("python");
    let output = cmd.output().expect("Failed to run grubble");

    // Sync-up must succeed; the file is then bumped from the tag version
    assert_eq!(output.status.code(), Some(0));

    let pyproject = std::fs::read_to_string(dir.path().join("pyproject.toml")).unwrap();
    assert!(
        pyproject.contains("1.0.1"),
        "expected file synced+bumped to 1.0.1, got: {}",
        pyproject
    );
}

#[test]
fn test_python_file_ahead_of_tag_fails() {
    let (dir, mut cmd) = setup_test_repo();

    // Add a fix commit so a bump would otherwise be triggered
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    // pyproject.toml is AHEAD of the v1.0.0 tag
    std::fs::write(
        dir.path().join("pyproject.toml"),
        "[project]\nversion = \"5.0.0\"\n",
    )
    .unwrap();

    cmd.arg("bump");
    cmd.arg("--preset");
    cmd.arg("python");
    let output = cmd.output().expect("Failed to run grubble");

    // Must fail (not silently use the file version as the bump base)
    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("5.0.0"),
        "expected file version in error, got: {}",
        stderr
    );
}

/// Set up a test repo that has a local bare "remote" added as origin.
/// Returns (work_dir, remote_dir, grubble_command) where the grubble command
/// is pre-configured to run in work_dir.
fn setup_test_repo_with_remote() -> (TempDir, TempDir, Command) {
    let remote_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();

    Command::new("git")
        .args(["init", "--bare", "--initial-branch=main"])
        .current_dir(&remote_dir)
        .output()
        .expect("Failed to init bare remote");

    Command::new("git")
        .args(["init", "--initial-branch=main"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to init working repo");

    Command::new("git")
        .args(["config", "user.email", "test@test.com"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to set git email");

    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to set git name");

    let remote_path = remote_dir.path().to_str().unwrap();
    Command::new("git")
        .args(["remote", "add", "origin", remote_path])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to add remote");

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "chore: initial commit"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to create initial commit");

    Command::new("git")
        .args(["tag", "v1.0.0"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to create tag");

    let mut cmd = Command::new(get_grubble_bin());
    cmd.current_dir(&work_dir);

    (work_dir, remote_dir, cmd)
}

#[test]
fn test_force_push_requires_git_branch() {
    let (_dir, mut cmd) = setup_test_repo();

    cmd.arg("bump");
    cmd.arg("--force-push");
    cmd.arg("--push");
    let output = cmd.output().expect("Failed to run grubble");

    assert_ne!(output.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--git-branch"),
        "expected clap validation error naming --git-branch on stderr, got: {}",
        stderr
    );
}

#[test]
fn test_force_push_without_push_succeeds_arg_layer() {
    // --force-push only modifies push behavior; without --push there's
    // nothing to force-push, so the bump should proceed normally.
    let (dir, mut cmd) = setup_test_repo();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: something"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");

    cmd.arg("bump");
    cmd.arg("--force-push");
    cmd.arg("--git-branch");
    cmd.arg("release/v9.9.9");
    let output = cmd.output().expect("Failed to run grubble");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "grubble failed: {}", stderr);
}

#[test]
fn test_push_to_branch() {
    let (work_dir, remote_dir, mut cmd) = setup_test_repo_with_remote();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: new feature"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.arg("bump");
    cmd.arg("--push");
    cmd.arg("--tag");
    cmd.arg("--git-branch");
    cmd.arg("release/v1.1.0");
    let output = cmd.output().expect("Failed to run grubble");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "grubble failed: {}", stderr);

    let ls_remote_output = Command::new("git")
        .args([
            "ls-remote",
            "--heads",
            remote_dir.path().to_str().unwrap(),
            "release/v1.1.0",
        ])
        .output()
        .expect("Failed to ls-remote");

    let ls_remote = String::from_utf8_lossy(&ls_remote_output.stdout);
    assert!(
        ls_remote.contains("refs/heads/release/v1.1.0"),
        "expected release/v1.1.0 on remote, got: {}",
        ls_remote
    );

    let ls_tags_output = Command::new("git")
        .args([
            "ls-remote",
            "--tags",
            remote_dir.path().to_str().unwrap(),
            "v1.1.0",
        ])
        .output()
        .expect("Failed to ls-remote tags");

    let ls_tags = String::from_utf8_lossy(&ls_tags_output.stdout);
    assert!(
        ls_tags.contains("refs/tags/v1.1.0"),
        "expected v1.1.0 tag on remote, got: {}",
        ls_tags
    );

    let ls_main_output = Command::new("git")
        .args([
            "ls-remote",
            "--heads",
            remote_dir.path().to_str().unwrap(),
            "main",
        ])
        .output()
        .expect("Failed to ls-remote main");

    let ls_main = String::from_utf8_lossy(&ls_main_output.stdout);
    assert!(
        !ls_main.contains("refs/heads/main"),
        "main should not have been pushed to, got: {}",
        ls_main
    );
}

#[test]
fn test_push_to_branch_with_force_tags() {
    let (work_dir, remote_dir, mut cmd) = setup_test_repo_with_remote();

    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat: new feature"])
        .current_dir(&work_dir)
        .output()
        .expect("Failed to create feat commit");

    cmd.arg("bump");
    cmd.arg("--push");
    cmd.arg("--tag");
    cmd.arg("--update-minor-tag");
    cmd.arg("--git-branch");
    cmd.arg("release/v1.1");
    let output = cmd.output().expect("Failed to run grubble");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "grubble failed: {}", stderr);

    let ls_remote_output = Command::new("git")
        .args([
            "ls-remote",
            "--heads",
            remote_dir.path().to_str().unwrap(),
            "release/v1.1",
        ])
        .output()
        .expect("Failed to ls-remote");

    let ls_remote = String::from_utf8_lossy(&ls_remote_output.stdout);
    assert!(
        ls_remote.contains("refs/heads/release/v1.1"),
        "expected release/v1.1 on remote, got: {}",
        ls_remote
    );

    let ls_tags_output = Command::new("git")
        .args([
            "ls-remote",
            "--tags",
            remote_dir.path().to_str().unwrap(),
            "v1.1",
        ])
        .output()
        .expect("Failed to ls-remote tags");

    let ls_tags = String::from_utf8_lossy(&ls_tags_output.stdout);
    assert!(
        ls_tags.contains("refs/tags/v1.1"),
        "expected v1.1 minor tag on remote, got: {}",
        ls_tags
    );
}

fn git_output(dir: &std::path::Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("Failed to run git");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// Repo at v1.0.0 with an uncommitted package.json and a pending fix commit,
/// so a node-preset run makes a bump commit.
fn setup_node_repo_with_fix() -> (TempDir, Command) {
    let (dir, cmd) = setup_test_repo();
    std::fs::write(
        dir.path().join("package.json"),
        "{\n  \"name\": \"demo\",\n  \"version\": \"1.0.0\"\n}\n",
    )
    .unwrap();
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: repair thing"])
        .current_dir(&dir)
        .output()
        .expect("Failed to create fix commit");
    (dir, cmd)
}

#[test]
fn test_runs_do_not_change_local_git_identity() {
    let (dir, _) = setup_node_repo_with_fix();

    for args in [
        vec!["preview", "--field", "bump-type"],
        vec!["preview"],
        vec!["preview", "--field", "version"],
        vec!["bump", "--preset", "node"],
    ] {
        let output = Command::new(get_grubble_bin())
            .args(&args)
            .current_dir(&dir)
            .output()
            .expect("Failed to run grubble");
        assert!(output.status.success(), "grubble {:?} failed", args);
        assert_eq!(
            git_output(dir.path(), &["config", "--local", "user.name"]),
            "Test User",
            "grubble {:?} changed user.name",
            args
        );
        assert_eq!(
            git_output(dir.path(), &["config", "--local", "user.email"]),
            "test@test.com",
            "grubble {:?} changed user.email",
            args
        );
    }

    // The bump commit uses the repo's own identity.
    assert_eq!(
        git_output(
            dir.path(),
            &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%s"]
        ),
        "Test User <test@test.com>|Test User <test@test.com>|chore: bump version to 1.0.1"
    );
}

#[test]
fn test_explicit_git_identity_applies_without_changing_config() {
    let (dir, mut cmd) = setup_node_repo_with_fix();

    cmd.args([
        "bump",
        "--preset",
        "node",
        "--git-user-name",
        "Release Bot",
        "--git-user-email",
        "release-bot@example.com",
    ]);
    let output = cmd.output().expect("Failed to run grubble");
    assert!(output.status.success());

    assert_eq!(
        git_output(dir.path(), &["log", "-1", "--format=%an <%ae>|%cn <%ce>"]),
        "Release Bot <release-bot@example.com>|Release Bot <release-bot@example.com>"
    );
    assert_eq!(
        git_output(dir.path(), &["config", "--local", "user.name"]),
        "Test User"
    );
    assert_eq!(
        git_output(dir.path(), &["config", "--local", "user.email"]),
        "test@test.com"
    );
}

#[test]
fn test_default_git_identity_when_none_configured() {
    let (dir, _) = setup_node_repo_with_fix();
    for key in ["user.name", "user.email"] {
        Command::new("git")
            .args(["config", "--local", "--unset", key])
            .current_dir(&dir)
            .output()
            .expect("Failed to unset git identity");
    }
    let empty_global = dir.path().join("empty-gitconfig");
    std::fs::write(&empty_global, "").unwrap();

    let output = Command::new(get_grubble_bin())
        .args(["bump", "--preset", "node"])
        .current_dir(&dir)
        .env("GIT_CONFIG_GLOBAL", &empty_global)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("EMAIL")
        .env_remove("GIT_AUTHOR_NAME")
        .env_remove("GIT_AUTHOR_EMAIL")
        .env_remove("GIT_COMMITTER_NAME")
        .env_remove("GIT_COMMITTER_EMAIL")
        .output()
        .expect("Failed to run grubble");
    assert!(
        output.status.success(),
        "grubble failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert_eq!(
        git_output(dir.path(), &["log", "-1", "--format=%an <%ae>"]),
        "grubble-bot <grubble-bot@noreply.local>"
    );
    assert_eq!(
        git_output(dir.path(), &["config", "--local", "--get", "user.name"]),
        ""
    );
}

fn setup_zero_major_repo(version: &str) -> (TempDir, Command) {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let path = temp_dir.path();

    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(path)
        .output()
        .expect("Failed to init git repo");
    Command::new("git")
        .args(["config", "user.email", "test@test.com"])
        .current_dir(path)
        .output()
        .expect("Failed to set git email");
    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(path)
        .output()
        .expect("Failed to set git name");
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "chore: initial commit"])
        .current_dir(path)
        .output()
        .expect("Failed to create initial commit");
    Command::new("git")
        .args(["tag", &format!("v{}", version)])
        .current_dir(path)
        .output()
        .expect("Failed to create tag");

    let mut cmd = Command::new(get_grubble_bin());
    cmd.current_dir(path);
    (temp_dir, cmd)
}

#[test]
fn test_zero_major_clamps_breaking_commit_by_default() {
    let (dir, _) = setup_zero_major_repo("0.3.2");
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat!: break api"])
        .current_dir(&dir)
        .output()
        .unwrap();

    // preview --output json
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["previous_version"], "0.3.2");
    assert_eq!(json["version"], "0.4.0");
    assert_eq!(json["bump_type"], "minor");
    assert_eq!(json["detected_bump_type"], "major");
    assert!(String::from_utf8_lossy(&out.stderr).contains("clamping detected MAJOR bump to MINOR"));

    // preview --field version stays clean on stdout
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--field", "version"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "0.4.0");
    assert!(out.stderr.is_empty());

    // preview --field bump-type returns effective bump
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--field", "bump-type"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "minor");
}

#[test]
fn test_zero_major_opt_out_via_config_and_cli() {
    let (dir, _) = setup_zero_major_repo("0.3.2");
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat!: break api"])
        .current_dir(&dir)
        .output()
        .unwrap();

    // CLI override
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--allow-major-on-zero", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["version"], "1.0.0");
    assert_eq!(json["bump_type"], "major");
    assert_eq!(json["detected_bump_type"], "major");

    // Config opt-out
    std::fs::write(
        dir.path().join(".versionrc.json"),
        r#"{ "allowMajorOnZero": true }"#,
    )
    .unwrap();
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["version"], "1.0.0");
    assert_eq!(json["bump_type"], "major");
}

#[test]
fn test_explicit_promotion_to_v1_and_subsequent_major_bump() {
    let (dir, _) = setup_zero_major_repo("0.9.4");

    // No new commits, allowMajorOnZero false — explicit promotion still tags v1.0.0
    let out = Command::new(get_grubble_bin())
        .args(["bump", "--version", "1.0.0", "--tag", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["version"], "1.0.0");
    assert_eq!(json["previous_version"], "0.9.4");
    assert_eq!(
        git_output(dir.path(), &["tag", "--list", "v1.0.0"]),
        "v1.0.0"
    );

    // Subsequent breaking commit advances 1.0.0 -> 2.0.0 without changing config
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "feat!: remove old flag"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let out = Command::new(get_grubble_bin())
        .args(["preview", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["version"], "2.0.0");
    assert_eq!(json["bump_type"], "major");
    assert_eq!(json["detected_bump_type"], "major");
}

#[test]
fn test_clamped_release_preserves_breaking_changelog_and_warns_v0_tag() {
    let (dir, _) = setup_zero_major_repo("0.3.2");
    std::fs::write(
        dir.path().join(".versionrc.json"),
        r#"{ "preset": "git", "changelog": true, "updateMajorTag": true }"#,
    )
    .unwrap();
    Command::new("git")
        .args([
            "commit",
            "--allow-empty",
            "-m",
            "feat!: drop legacy endpoint",
        ])
        .current_dir(&dir)
        .output()
        .unwrap();

    let out = Command::new(get_grubble_bin())
        .args(["bump", "--tag", "--output", "json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["version"], "0.4.0");
    assert_eq!(json["bump_type"], "minor");
    assert_eq!(json["detected_bump_type"], "major");
    assert!(String::from_utf8_lossy(&out.stderr).contains("floating v0 tag"));

    let changelog = std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
    assert!(changelog.contains("**BREAKING:** drop legacy endpoint"));
}

#[test]
fn test_git_preset_respects_custom_tag_prefix() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();
    Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(path)
        .output()
        .unwrap();
    Command::new("git")
        .args(["config", "user.email", "t@t.com"])
        .current_dir(path)
        .output()
        .unwrap();
    Command::new("git")
        .args(["config", "user.name", "T"])
        .current_dir(path)
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "chore: init"])
        .current_dir(path)
        .output()
        .unwrap();
    Command::new("git")
        .args(["tag", "release-0.4.0"])
        .current_dir(path)
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "fix: bug"])
        .current_dir(path)
        .output()
        .unwrap();
    std::fs::write(
        path.join(".versionrc.json"),
        r#"{ "preset": "git", "tagPrefix": "release-" }"#,
    )
    .unwrap();

    let out = Command::new(get_grubble_bin())
        .args(["preview", "--output", "json"])
        .current_dir(path)
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["previous_version"], "0.4.0");
    assert_eq!(json["version"], "0.4.1");
    assert_eq!(json["bump_type"], "patch");
}
