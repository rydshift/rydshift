//! What every test of the driver's command line runs it with.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A directory of this test's own, emptied.
pub fn scratch(name: &str) -> Result<PathBuf, String> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("driver")
        .join(name);
    match std::fs::remove_dir_all(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot empty {}: {error}", directory.display())),
    }
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot make {}: {error}", directory.display()))?;
    Ok(directory)
}

/// The TypeScript back end's plugin, built beside the driver.
pub fn plugin() -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_rydshift-driver")).with_file_name(format!(
        "rydshift-typescript{}",
        std::env::consts::EXE_SUFFIX
    ))
}

/// The driver, with the TypeScript back end's plugin built beside it.
pub fn driver() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rydshift-driver"));
    command.env("RYDSHIFT_PLUGIN", plugin());
    command
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub fn write(path: &Path, content: &str) -> Result<(), String> {
    std::fs::write(path, content)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}
