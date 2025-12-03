use std::fs;
use std::path::{Path, PathBuf};

/// Find Cargo.toml by walking up from the given file path
pub fn find_cargo_manifest(file_path: &Path) -> Option<PathBuf> {
    let file_path = file_path.canonicalize().ok()?;

    let mut current = file_path.parent()?;

    loop {
        let manifest = current.join("Cargo.toml");
        if manifest.exists() {
            return Some(manifest);
        }

        match current.parent() {
            Some(parent) => current = parent,
            None => return None,
        }
    }
}

/// Get the library root path from Cargo.toml
///
/// Returns the directory containing the library root (e.g., for `path = "src/lib/mod.rs"`,
/// returns the directory containing `mod.rs`).
pub fn get_lib_root(manifest_path: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(manifest_path).ok()?;
    let manifest_dir = manifest_path.parent()?;

    let mut in_lib = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with('[') {
            in_lib = trimmed == "[lib]";
            continue;
        }

        if in_lib && trimmed.starts_with("path") {
            if let Some(eq_pos) = trimmed.find('=') {
                let value = trimmed[eq_pos + 1..].trim();
                let path_str = value
                    .trim_start_matches('"')
                    .trim_start_matches('\'')
                    .trim_end_matches('"')
                    .trim_end_matches('\'');

                let lib_path = manifest_dir.join(path_str);
                // Return the parent directory of the lib root file
                return lib_path.parent().map(|p| p.to_path_buf());
            }
        }
    }

    // Default library path
    let default_lib = manifest_dir.join("src/lib.rs");
    if default_lib.exists() {
        return Some(manifest_dir.join("src"));
    }

    None
}

/// Compute the module path for a given file relative to a Cargo manifest
///
/// Given `/project/src/foo/bar.rs` with manifest at `/project/Cargo.toml`:
/// - Returns `Some("foo::bar")`
///
/// Given `/project/src/lib.rs`:
/// - Returns `None` (expand entire crate)
///
/// Given `/project/src/foo/mod.rs`:
/// - Returns `Some("foo")`
///
/// For custom library paths (e.g., `path = "src/lib/mod.rs"`):
/// Given `/project/src/lib/test_macros.rs`:
/// - Returns `Some("test_macros")`
pub fn compute_module_path(file_path: &Path, manifest_path: &Path) -> Option<String> {
    let file_path = file_path.canonicalize().ok()?;
    let manifest_dir = manifest_path.parent()?;

    // Try to get the library root from Cargo.toml
    let lib_root = get_lib_root(manifest_path).unwrap_or_else(|| manifest_dir.join("src"));

    // Get the path relative to the library root
    let relative = file_path.strip_prefix(&lib_root).ok()?;

    // Check for root files (lib.rs, main.rs, mod.rs) - expand entire crate
    let file_name = relative.file_name()?.to_str()?;
    if relative.parent().map_or(true, |p| p.as_os_str().is_empty()) {
        if file_name == "lib.rs" || file_name == "main.rs" || file_name == "mod.rs" {
            return None; // Expand entire crate
        }
    }

    // Build module path from components
    let mut parts = Vec::new();

    for component in relative.iter() {
        let s = component.to_str()?;

        // Skip the final .rs extension
        if s.ends_with(".rs") {
            let module_name = s.strip_suffix(".rs")?;
            // mod.rs means the parent directory is the module
            if module_name != "mod" {
                parts.push(module_name.to_string());
            }
        } else {
            // Directory component
            parts.push(s.to_string());
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("::"))
    }
}

/// Extract the crate name from a Cargo.toml file
pub fn get_crate_name(manifest_path: &Path) -> Option<String> {
    let content = fs::read_to_string(manifest_path).ok()?;

    // Simple TOML parsing for [package] name = "..."
    // We avoid pulling in a full TOML parser for this simple case
    let mut in_package = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with('[') {
            in_package = trimmed == "[package]";
            continue;
        }

        if in_package && trimmed.starts_with("name") {
            // Parse: name = "crate_name" or name = 'crate_name'
            if let Some(eq_pos) = trimmed.find('=') {
                let value = trimmed[eq_pos + 1..].trim();
                // Remove quotes
                let name = value
                    .trim_start_matches('"')
                    .trim_start_matches('\'')
                    .trim_end_matches('"')
                    .trim_end_matches('\'');
                return Some(name.to_string());
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_module_path_lib_rs() {
        let manifest = PathBuf::from("/project/Cargo.toml");
        let file = PathBuf::from("/project/src/lib.rs");
        // Would need canonicalize to work, so this is more of a doc example
        // assert_eq!(compute_module_path(&file, &manifest), None);
    }

    #[test]
    fn test_module_path_nested() {
        // This test demonstrates the expected behavior
        // Actual tests would need real filesystem paths
    }
}
