//! Generated code run as its users run it.

use std::path::Path;
use std::process::{Command, Output};

/// Runs `script` under Deno, the runtime imported from this repository.
pub fn deno(script: &Path) -> Result<Output, String> {
    Command::new("deno")
        .args(["run", "-A", "--import-map"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../deno.json"))
        .arg(script)
        .output()
        .map_err(|error| format!("cannot run deno: {error}"))
}
