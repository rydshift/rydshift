pub mod cargo;
mod error;

pub use cargo::get_crate_name;
pub use error::ExpansionError;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use tokio::process::Command as AsyncCommand;
use tokio::time::timeout;

/// Configuration for macro expansion
#[derive(Debug, Clone)]
pub struct ExpansionConfig {
    /// Whether expansion is enabled
    pub enabled: bool,

    /// Explicit path to Cargo.toml (auto-detected if None)
    pub manifest_path: Option<String>,

    /// Features to enable during expansion
    pub features: Vec<String>,

    /// Use release profile for expansion
    pub release: bool,

    /// Timeout for cargo expand command
    pub timeout: Duration,
}

impl Default for ExpansionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            manifest_path: None,
            features: Vec::new(),
            release: false,
            timeout: Duration::from_secs(60),
        }
    }
}

/// Result of attempting macro expansion
pub enum ExpansionResult {
    /// Successfully expanded source code
    Expanded(String),

    /// Raw source code (expansion skipped or unavailable)
    Raw(String),

    /// Expansion failed with an error
    Error(ExpansionError),
}

/// Expand macros in a Rust source file using cargo expand
///
/// If expansion is disabled or fails gracefully, returns the raw source.
/// If expansion fails with a hard error, returns an error.
pub fn expand_source(config: &ExpansionConfig, input_path: &Path) -> ExpansionResult {
    // If expansion is disabled, read raw source
    if !config.enabled {
        return match fs::read_to_string(input_path) {
            Ok(content) => ExpansionResult::Raw(content),
            Err(e) => ExpansionResult::Error(ExpansionError::from(e)),
        };
    }

    // Find Cargo.toml
    let manifest_path = match &config.manifest_path {
        Some(path) => std::path::PathBuf::from(path),
        None => match cargo::find_cargo_manifest(input_path) {
            Some(path) => path,
            None => return ExpansionResult::Error(ExpansionError::ManifestNotFound),
        },
    };

    // Compute module path for targeted expansion
    let module_path = cargo::compute_module_path(input_path, &manifest_path);

    // Build cargo expand command
    let mut cmd = Command::new("cargo");
    cmd.arg("expand");
    cmd.arg("--manifest-path").arg(&manifest_path);
    cmd.arg("--lib"); // Expand the library target

    // --ugly only works when expanding the entire crate, not single items
    if module_path.is_none() {
        cmd.arg("--ugly"); // Skip rustfmt for consistent output
    }

    // Add features if specified
    if !config.features.is_empty() {
        cmd.arg("--features").arg(config.features.join(","));
    }

    // Add release flag if specified
    if config.release {
        cmd.arg("--release");
    }

    // Add module path for targeted expansion
    if let Some(ref module) = module_path {
        cmd.arg(module);
    }

    // Set working directory to manifest directory
    if let Some(manifest_dir) = manifest_path.parent() {
        cmd.current_dir(manifest_dir);
    }

    // Execute cargo expand
    let output = match cmd.output() {
        Ok(output) => output,
        Err(e) => {
            // Check if cargo-expand is not installed
            if e.kind() == std::io::ErrorKind::NotFound {
                return ExpansionResult::Error(ExpansionError::NotInstalled);
            }
            return ExpansionResult::Error(ExpansionError::from(e));
        }
    };

    if output.status.success() {
        match String::from_utf8(output.stdout) {
            Ok(expanded) => ExpansionResult::Expanded(expanded),
            Err(e) => ExpansionResult::Error(ExpansionError::from(e)),
        }
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // Check for common error patterns
        if stderr.contains("no such subcommand: `expand`") {
            return ExpansionResult::Error(ExpansionError::NotInstalled);
        }

        // Check if it's a compilation error
        if stderr.contains("error[E") || stderr.contains("error: ") {
            return ExpansionResult::Error(ExpansionError::CompilationError(stderr));
        }

        ExpansionResult::Error(ExpansionError::Failed {
            stderr,
            exit_code: output.status.code(),
        })
    }
}

/// Check if cargo-expand is available
pub fn is_cargo_expand_available() -> bool {
    Command::new("cargo")
        .args(["expand", "--version"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Async version of expand_source with timeout support
///
/// If expansion is disabled, returns the raw source.
/// If expansion times out, returns an error.
/// If expansion fails with a hard error, returns an error.
pub async fn expand_source_async(config: &ExpansionConfig, input_path: &Path) -> ExpansionResult {
    // If expansion is disabled, read raw source
    if !config.enabled {
        return match fs::read_to_string(input_path) {
            Ok(content) => ExpansionResult::Raw(content),
            Err(e) => ExpansionResult::Error(ExpansionError::from(e)),
        };
    }

    // Find Cargo.toml
    let manifest_path = match &config.manifest_path {
        Some(path) => std::path::PathBuf::from(path),
        None => match cargo::find_cargo_manifest(input_path) {
            Some(path) => path,
            None => return ExpansionResult::Error(ExpansionError::ManifestNotFound),
        },
    };

    // Compute module path for targeted expansion
    let module_path = cargo::compute_module_path(input_path, &manifest_path);

    // Build cargo expand command (async version)
    let mut cmd = AsyncCommand::new("cargo");
    cmd.arg("expand");
    cmd.arg("--manifest-path").arg(&manifest_path);
    cmd.arg("--lib"); // Expand the library target

    // --ugly only works when expanding the entire crate, not single items
    if module_path.is_none() {
        cmd.arg("--ugly"); // Skip rustfmt for consistent output
    }

    // Add features if specified
    if !config.features.is_empty() {
        cmd.arg("--features").arg(config.features.join(","));
    }

    // Add release flag if specified
    if config.release {
        cmd.arg("--release");
    }

    // Add module path for targeted expansion
    if let Some(ref module) = module_path {
        cmd.arg(module);
    }

    // Set working directory to manifest directory
    if let Some(manifest_dir) = manifest_path.parent() {
        cmd.current_dir(manifest_dir);
    }

    // Execute cargo expand with timeout
    let result = timeout(config.timeout, cmd.output()).await;

    match result {
        Ok(Ok(output)) => {
            if output.status.success() {
                match String::from_utf8(output.stdout) {
                    Ok(expanded) => ExpansionResult::Expanded(expanded),
                    Err(e) => ExpansionResult::Error(ExpansionError::from(e)),
                }
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();

                // Check for common error patterns
                if stderr.contains("no such subcommand: `expand`") {
                    return ExpansionResult::Error(ExpansionError::NotInstalled);
                }

                // Check if it's a compilation error
                if stderr.contains("error[E") || stderr.contains("error: ") {
                    return ExpansionResult::Error(ExpansionError::CompilationError(stderr));
                }

                ExpansionResult::Error(ExpansionError::Failed {
                    stderr,
                    exit_code: output.status.code(),
                })
            }
        }
        Ok(Err(e)) => {
            // Check if cargo-expand is not installed
            if e.kind() == std::io::ErrorKind::NotFound {
                return ExpansionResult::Error(ExpansionError::NotInstalled);
            }
            ExpansionResult::Error(ExpansionError::from(e))
        }
        Err(_) => {
            // Timeout - return timeout error
            ExpansionResult::Error(ExpansionError::Timeout)
        }
    }
}
