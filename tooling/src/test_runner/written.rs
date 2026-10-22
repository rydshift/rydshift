//! What a build wrote.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::arguments::RunnerError;

/// Every file under `directory`, by its path from there.
pub(super) fn files(directory: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, RunnerError> {
    let mut found = BTreeMap::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let listing = fs::read_dir(&current).map_err(|error| {
            RunnerError::io(format!("failed to list {}", current.display()), error)
        })?;
        for entry in listing {
            let path = entry
                .map_err(|error| {
                    RunnerError::io(format!("failed to list {}", current.display()), error)
                })?
                .path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let content = fs::read(&path).map_err(|error| {
                RunnerError::io(format!("failed to read {}", path.display()), error)
            })?;
            let relative = path.strip_prefix(directory).unwrap_or(&path).to_path_buf();
            found.insert(relative, content);
        }
    }
    Ok(found)
}
