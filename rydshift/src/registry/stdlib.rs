//! Standard library registry loading.
//!
//! This module handles loading rustdoc JSON for the Rust standard library (std/core).

#![allow(dead_code)]

use super::parser::RustdocJson;
use super::{RegistryError, TypeRegistry};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Standard library registry provider
pub struct StdlibRegistry {
    registry: TypeRegistry,
}

impl StdlibRegistry {
    /// Load std/core rustdoc JSON
    ///
    /// This tries multiple strategies:
    /// 1. Load from sysroot if pre-built JSON exists
    /// 2. Generate via cargo +nightly doc if needed
    pub fn load() -> Result<Self, RegistryError> {
        // Try loading from sysroot first
        if let Ok(sysroot) = get_sysroot() {
            // Check common locations for pre-built JSON
            let json_locations = [
                sysroot.join("share/doc/rust/json/std.json"),
                sysroot.join("share/doc/rust/json/core.json"),
            ];

            for path in &json_locations {
                if path.exists() {
                    if let Ok(registry) = Self::load_from_path(path) {
                        return Ok(Self { registry });
                    }
                }
            }
        }

        // Try to generate stdlib JSON
        Self::generate_stdlib_json()
    }

    /// Load from a specific JSON file
    pub fn load_from_path(path: &Path) -> Result<TypeRegistry, RegistryError> {
        let json = RustdocJson::from_file(path)?;
        TypeRegistry::from_rustdoc(json)
    }

    /// Load from multiple JSON files and merge them
    pub fn load_from_paths(paths: &[&Path]) -> Result<TypeRegistry, RegistryError> {
        let mut registry = TypeRegistry::new();

        for path in paths {
            if path.exists() {
                let json = RustdocJson::from_file(path)?;
                let crate_registry = TypeRegistry::from_rustdoc(json)?;
                registry.merge(crate_registry);
            }
        }

        Ok(registry)
    }

    /// Generate stdlib JSON using cargo doc
    fn generate_stdlib_json() -> Result<Self, RegistryError> {
        // Check if nightly toolchain is available
        let nightly_check = Command::new("rustup")
            .args(["run", "nightly", "rustc", "--version"])
            .output();

        if nightly_check.is_err() || !nightly_check.as_ref().unwrap().status.success() {
            return Err(RegistryError::StdlibGeneration(
                "Nightly toolchain not available. Install with: rustup toolchain install nightly"
                    .to_string(),
            ));
        }

        // Create a temporary project to generate std docs
        let temp_dir = std::env::temp_dir().join("rydshift-stdlib-gen");

        // Clean up any previous attempt
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        // Write minimal Cargo.toml
        std::fs::write(
            temp_dir.join("Cargo.toml"),
            r#"[package]
name = "stdlib-gen"
version = "0.1.0"
edition = "2021"

[lib]
path = "lib.rs"
"#,
        )?;

        // Write minimal lib.rs that uses std types
        std::fs::write(
            temp_dir.join("lib.rs"),
            r#"//! Minimal crate for generating std documentation
pub use std::*;
"#,
        )?;

        // Run cargo +nightly doc --output-format json
        let output = Command::new("cargo")
            .args([
                "+nightly",
                "doc",
                "--output-format",
                "json",
                "-Z",
                "unstable-options",
            ])
            .current_dir(&temp_dir)
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(RegistryError::StdlibGeneration(format!(
                "cargo doc failed: {}",
                stderr
            )));
        }

        // Load the generated JSON
        let json_path = temp_dir.join("target/doc/stdlib_gen.json");

        if !json_path.exists() {
            return Err(RegistryError::StdlibGeneration(
                "Generated JSON file not found".to_string(),
            ));
        }

        let registry = Self::load_from_path(&json_path)?;

        // Clean up temp directory
        let _ = std::fs::remove_dir_all(&temp_dir);

        Ok(Self { registry })
    }

    /// Get a reference to the registry
    pub fn registry(&self) -> &TypeRegistry {
        &self.registry
    }

    /// Take ownership of the registry
    pub fn into_registry(self) -> TypeRegistry {
        self.registry
    }
}

/// Get the Rust sysroot path
fn get_sysroot() -> Result<PathBuf, RegistryError> {
    let output = Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()?;

    if !output.status.success() {
        return Err(RegistryError::Sysroot);
    }

    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(PathBuf::from(sysroot))
}

/// Load a crate's rustdoc JSON from a cargo project
pub fn load_crate_json(
    crate_name: &str,
    manifest_path: Option<&Path>,
) -> Result<TypeRegistry, RegistryError> {
    // Determine target directory
    let target_dir = if let Some(manifest) = manifest_path {
        manifest.parent().unwrap_or(Path::new(".")).join("target")
    } else {
        PathBuf::from("target")
    };

    // Look for JSON in target/doc
    let json_path = target_dir.join("doc").join(format!("{}.json", crate_name));

    if json_path.exists() {
        return StdlibRegistry::load_from_path(&json_path);
    }

    // Try to generate it
    let mut cmd = Command::new("cargo");
    cmd.args([
        "+nightly",
        "doc",
        "--output-format",
        "json",
        "-Z",
        "unstable-options",
        "-p",
        crate_name,
    ]);

    if let Some(manifest) = manifest_path {
        cmd.arg("--manifest-path").arg(manifest);
    }

    let output = cmd.output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(RegistryError::StdlibGeneration(format!(
            "cargo doc for {} failed: {}",
            crate_name, stderr
        )));
    }

    StdlibRegistry::load_from_path(&json_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_sysroot() {
        // This should work if rustc is installed
        let result = get_sysroot();
        if result.is_ok() {
            let sysroot = result.unwrap();
            assert!(sysroot.exists());
        }
    }
}
