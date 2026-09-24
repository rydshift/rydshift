//! Configuration file support for rydshift.
//!
//! Loads and parses `rydshift.toml` from the project root.
//! Configuration file values are merged with CLI arguments,
//! with CLI arguments taking precedence.

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Complete rydshift configuration loaded from `rydshift.toml`.
///
/// Unknown keys are rejected so a misspelled or unsupported setting fails loudly
/// instead of silently falling back to its default.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RydshiftConfig {
    /// Report configuration.
    pub report: ReportConfig,
    /// Macro expansion configuration.
    pub expansion: ExpansionConfig,
    /// Diagnostic configuration.
    pub diagnostics: DiagnosticConfig,
}

/// Supported output formats, chosen by the output file's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    TypeScript,
    JavaScript,
}

impl OutputFormat {
    /// Detect format from file extension.
    pub fn from_extension(path: &str) -> Option<Self> {
        if path.ends_with(".ts") {
            Some(Self::TypeScript)
        } else if path.ends_with(".js") {
            Some(Self::JavaScript)
        } else {
            None
        }
    }
}

/// Diagnostics report configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReportConfig {
    /// Whether to generate the diagnostics report.
    pub enabled: bool,
    /// Custom path for the report file.
    /// Defaults to `rydshift-report.md` in the output directory.
    pub path: Option<PathBuf>,
}

impl Default for ReportConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            path: None,
        }
    }
}

/// Macro expansion configuration. CLI flags override these values.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExpansionConfig {
    /// Whether macro expansion is enabled.
    pub enabled: bool,
    /// Features to enable during expansion.
    pub features: Vec<String>,
    /// Use release profile for expansion.
    pub release: bool,
    /// Path to Cargo.toml (auto-detected if None).
    pub manifest_path: Option<PathBuf>,
}

impl Default for ExpansionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            features: Vec::new(),
            release: false,
            manifest_path: None,
        }
    }
}

/// Diagnostic output configuration.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DiagnosticConfig {
    /// Treat warnings as errors.
    pub warnings_as_errors: bool,
}

/// A `rydshift.toml` that exists but cannot be read or parsed.
#[derive(Debug)]
pub struct ConfigError {
    path: PathBuf,
    message: String,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid {}: {}", self.path.display(), self.message)
    }
}

impl std::error::Error for ConfigError {}

impl RydshiftConfig {
    /// Load configuration from `rydshift.toml` in the given directory.
    /// Returns `Ok(None)` if the file doesn't exist.
    pub fn load(dir: &Path) -> Result<Option<Self>, ConfigError> {
        let config_path = dir.join("rydshift.toml");
        if !config_path.exists() {
            return Ok(None);
        }
        let config_error = |message: String| ConfigError {
            path: config_path.clone(),
            message,
        };
        let content =
            fs::read_to_string(&config_path).map_err(|error| config_error(error.to_string()))?;
        let mut config: Self =
            toml::from_str(&content).map_err(|error| config_error(error.to_string()))?;
        config.resolve_paths(dir);
        Ok(Some(config))
    }

    /// Resolve relative paths against the directory holding `rydshift.toml`.
    fn resolve_paths(&mut self, dir: &Path) {
        for path in [&mut self.report.path, &mut self.expansion.manifest_path]
            .into_iter()
            .flatten()
        {
            if path.is_relative() {
                *path = dir.join(&*path);
            }
        }
    }

    /// Load configuration, searching up the directory tree from `start`.
    /// Returns the first `rydshift.toml` found.
    pub fn discover(start: &Path) -> Result<Option<Self>, ConfigError> {
        let start_dir = if start.is_file() {
            start.parent().unwrap_or(start)
        } else {
            start
        };
        for dir in start_dir.ancestors() {
            if let Some(config) = Self::load(dir)? {
                return Ok(Some(config));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = RydshiftConfig::default();
        assert!(config.report.enabled);
        assert!(config.expansion.enabled);
        assert!(!config.diagnostics.warnings_as_errors);
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
[report]
enabled = false
"#;
        let config: RydshiftConfig = toml::from_str(toml).unwrap();
        assert!(!config.report.enabled);
        // Other fields should be defaults
        assert!(config.expansion.enabled);
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r#"
[report]
enabled = true
path = "reports/compilation.md"

[expansion]
enabled = false
features = ["feature1", "feature2"]
release = true

[diagnostics]
warnings_as_errors = true
"#;
        let config: RydshiftConfig = toml::from_str(toml).unwrap();
        assert!(config.report.enabled);
        assert_eq!(
            config.report.path,
            Some(PathBuf::from("reports/compilation.md"))
        );
        assert!(!config.expansion.enabled);
        assert_eq!(config.expansion.features, vec!["feature1", "feature2"]);
        assert!(config.expansion.release);
        assert!(config.diagnostics.warnings_as_errors);
    }

    #[test]
    fn test_unknown_key_is_rejected() {
        let toml = r#"
[expansion]
enable = false
"#;
        assert!(toml::from_str::<RydshiftConfig>(toml).is_err());
    }

    #[test]
    fn test_relative_paths_resolve_against_config_dir() {
        let dir = std::env::temp_dir().join("rydshift-config-relative");
        fs::create_dir_all(&dir).expect("create temp dir");
        fs::write(
            dir.join("rydshift.toml"),
            "[expansion]\nmanifest_path = \"crate/Cargo.toml\"\n",
        )
        .expect("write config");
        let config = RydshiftConfig::load(&dir)
            .expect("config loads")
            .expect("config exists");
        assert_eq!(
            config.expansion.manifest_path,
            Some(dir.join("crate/Cargo.toml"))
        );
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn test_malformed_config_is_an_error() {
        let dir = std::env::temp_dir().join("rydshift-config-malformed");
        fs::create_dir_all(&dir).expect("create temp dir");
        fs::write(dir.join("rydshift.toml"), "[output\nformat = 1").expect("write config");
        let error = RydshiftConfig::load(&dir).expect_err("malformed config must not load");
        assert!(error.to_string().contains("rydshift.toml"), "{error}");
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }

    #[test]
    fn test_output_format_from_extension() {
        assert_eq!(
            OutputFormat::from_extension("output.ts"),
            Some(OutputFormat::TypeScript)
        );
        assert_eq!(
            OutputFormat::from_extension("output.js"),
            Some(OutputFormat::JavaScript)
        );
        assert_eq!(OutputFormat::from_extension("output.rs"), None);
    }
}
