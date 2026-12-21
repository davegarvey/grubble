use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::error::{BumperError, BumperResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default = "default_package_files")]
    pub package_files: Vec<String>,

    #[serde(default = "default_commit_prefix")]
    pub commit_prefix: String,

    #[serde(default = "default_tag_prefix")]
    pub tag_prefix: String,

    #[serde(default)]
    pub push: bool,

    #[serde(default)]
    pub force_push: bool,

    #[serde(default)]
    pub tag: bool,

    #[serde(default = "default_preset")]
    pub preset: String,

    #[serde(default)]
    pub release_notes: bool,

    /// Identity for grubble's own commits and tags. When unset, git's
    /// configured identity is used, falling back to grubble-bot.
    #[serde(default)]
    pub git_user_name: Option<String>,

    #[serde(default)]
    pub git_user_email: Option<String>,

    #[serde(default = "default_types")]
    pub types: HashMap<String, String>,

    /// Update major version tag (e.g., v4 pointing to latest v4.x.x)
    #[serde(default)]
    pub update_major_tag: bool,

    /// Update minor version tag (e.g., v4.1 pointing to latest v4.1.x)
    #[serde(default)]
    pub update_minor_tag: bool,

    /// Generate and maintain a CHANGELOG.md file
    #[serde(default)]
    pub changelog: bool,

    /// Allow detected major bumps to promote 0.x.x to 1.0.0.
    /// Defaults to false so initial-development releases stay within 0.x.x.
    #[serde(default)]
    pub allow_major_on_zero: bool,
}

fn default_package_files() -> Vec<String> {
    vec![]
}

fn default_commit_prefix() -> String {
    "chore: bump version".to_string()
}

fn default_tag_prefix() -> String {
    "v".to_string()
}

fn default_preset() -> String {
    "git".to_string()
}

fn default_types() -> HashMap<String, String> {
    let mut types = HashMap::new();
    types.insert("feat".to_string(), "minor".to_string());
    types.insert("fix".to_string(), "patch".to_string());
    types.insert("build".to_string(), "none".to_string());
    types.insert("chore".to_string(), "none".to_string());
    types.insert("ci".to_string(), "none".to_string());
    types.insert("docs".to_string(), "none".to_string());
    types.insert("style".to_string(), "none".to_string());
    types.insert("refactor".to_string(), "none".to_string());
    types.insert("perf".to_string(), "none".to_string());
    types.insert("test".to_string(), "none".to_string());
    types
}

impl Default for Config {
    fn default() -> Self {
        Config {
            package_files: default_package_files(),
            commit_prefix: default_commit_prefix(),
            tag_prefix: default_tag_prefix(),
            push: false,
            force_push: false,
            tag: false,
            preset: default_preset(),
            release_notes: false,
            git_user_name: None,
            git_user_email: None,
            types: default_types(),
            update_major_tag: false,
            update_minor_tag: false,
            changelog: false,
            allow_major_on_zero: false,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        Self::load_from_path(".versionrc.json")
    }

    /// Load the project configuration and fail if the file is invalid.
    ///
    /// A missing configuration file is valid and uses the built-in defaults.
    /// This strict variant is used by CI validation, while normal runs retain
    /// the historical fallback behavior in `load`.
    pub fn load_strict() -> BumperResult<Self> {
        Self::load_strict_from_path(".versionrc.json")
    }

    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Self {
        match Self::load_strict_from_path(path.as_ref()) {
            Ok(config) => config,
            Err(error) => {
                eprintln!("Warning: {}; using default config", error);
                Config::default()
            }
        }
    }

    fn load_strict_from_path<P: AsRef<Path>>(path: P) -> BumperResult<Self> {
        let path = path.as_ref();
        match fs::read_to_string(path) {
            Ok(content) => serde_json::from_str::<Config>(&content).map_err(|error| {
                BumperError::InvalidConfig(format!("{}: {}", path.display(), error))
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn loads_package_files_array_from_config() {
        let config_file = NamedTempFile::new().unwrap();
        fs::write(
            config_file.path(),
            r#"{
                "preset": "python",
                "packageFiles": ["pyproject.toml", "agentflow/main.py"]
            }"#,
        )
        .unwrap();

        let config = Config::load_from_path(config_file.path());

        assert_eq!(config.preset, "python");
        assert_eq!(
            config.package_files,
            vec!["pyproject.toml", "agentflow/main.py"]
        );
        assert!(!config.allow_major_on_zero);
    }

    #[test]
    fn loads_allow_major_on_zero_from_config() {
        let config_file = NamedTempFile::new().unwrap();
        fs::write(config_file.path(), r#"{ "allowMajorOnZero": true }"#).unwrap();

        let config = Config::load_from_path(config_file.path());

        assert!(config.allow_major_on_zero);
    }
}
