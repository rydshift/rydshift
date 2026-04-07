//! Configuration file support for rydshift.
//!
//! Loads and parses `rydshift.toml` from the project root.
//! Configuration file values are merged with CLI arguments,
//! with CLI arguments taking precedence.

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Complete rydshift configuration loaded from `rydshift.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RydshiftConfig {
    /// Output configuration.
    pub output: OutputConfig,
    /// Report configuration.
    pub report: ReportConfig,
    /// Macro expansion configuration.
    pub expansion: ExpansionConfig,
    /// Diagnostic configuration.
    pub diagnostics: DiagnosticConfig,
}

/// Output format and path configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    /// Output format: "typescript" or "javascript".
    pub format: OutputFormat,
    /// Output file or directory path.
    pub path: Option<PathBuf>,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::TypeScript,
            path: None,
        }
    }
}

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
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
#[serde(default)]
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

/// Macro expansion configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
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
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DiagnosticConfig {
    /// Verbosity level: "quiet", "normal", or "verbose".
    pub verbosity: Verbosity,
    /// Treat warnings as errors.
    pub warnings_as_errors: bool,
}

impl Default for DiagnosticConfig {
    fn default() -> Self {
        Self {
            verbosity: Verbosity::Normal,
            warnings_as_errors: false,
        }
    }
}

/// Verbosity levels for diagnostic output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verbosity {
    /// Suppress all but error output.
    Quiet,
    /// Default verbosity.
    #[default]
    Normal,
    /// Extra verbose output.
    Verbose,
}

impl RydshiftConfig {
    /// Load configuration from `rydshift.toml` in the given directory.
    /// Returns `None` if the file doesn't exist.
    pub fn load(dir: &Path) -> Option<Self> {
        let config_path = dir.join("rydshift.toml");
        if !config_path.exists() {
            return None;
        }

        let content = fs::read_to_string(&config_path).ok()?;
        match toml::from_str(&content) {
            Ok(config) => Some(config),
            Err(e) => {
                eprintln!("Warning: Failed to parse rydshift.toml: {}", e);
                None
            }
        }
    }

    /// Load configuration, searching up the directory tree from `start`.
    /// Returns the first `rydshift.toml` found.
    pub fn discover(start: &Path) -> Option<Self> {
        let mut current = if start.is_file() {
            start.parent()?
        } else {
            start
        };

        loop {
            if let Some(config) = Self::load(current) {
                return Some(config);
            }
            current = current.parent()?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = RydshiftConfig::default();
        assert!(matches!(config.output.format, OutputFormat::TypeScript));
        assert!(config.report.enabled);
        assert!(config.expansion.enabled);
        assert!(matches!(config.diagnostics.verbosity, Verbosity::Normal));
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
[output]
format = "javascript"
"#;
        let config: RydshiftConfig = toml::from_str(toml).unwrap();
        assert!(matches!(config.output.format, OutputFormat::JavaScript));
        // Other fields should be defaults
        assert!(config.report.enabled);
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r#"
[output]
format = "typescript"
path = "dist/"

[report]
enabled = true
path = "reports/compilation.md"

[expansion]
enabled = false
features = ["feature1", "feature2"]
release = true

[diagnostics]
verbosity = "verbose"
warnings_as_errors = true
"#;
        let config: RydshiftConfig = toml::from_str(toml).unwrap();
        assert!(matches!(config.output.format, OutputFormat::TypeScript));
        assert_eq!(config.output.path, Some(PathBuf::from("dist/")));
        assert!(config.report.enabled);
        assert_eq!(
            config.report.path,
            Some(PathBuf::from("reports/compilation.md"))
        );
        assert!(!config.expansion.enabled);
        assert_eq!(config.expansion.features, vec!["feature1", "feature2"]);
        assert!(config.expansion.release);
        assert!(matches!(config.diagnostics.verbosity, Verbosity::Verbose));
        assert!(config.diagnostics.warnings_as_errors);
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
