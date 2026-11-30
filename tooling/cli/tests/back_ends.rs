//! The driver knows no output language: a back end is a plugin it runs, so none is among the
//! crates it is built of.

use std::path::Path;
use std::process::Command;

/// The back ends of the repository, by their packages.
const BACK_ENDS: [&str; 4] = [
    "rydshift_csharp",
    "rydshift_kotlin",
    "rydshift_swift",
    "rydshift_typescript",
];

#[test]
fn the_driver_is_built_of_no_back_end() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(&root)
        .args(["tree", "-p", "rydshift_driver", "--edges", "normal,build"])
        .args(["--prefix", "none", "--format", "{p}"])
        .output()
        .map_err(|error| format!("cannot run cargo tree: {error}"))?;
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8_lossy(&output.stdout);
    let built_of: Vec<&str> = tree
        .lines()
        .filter(|line| {
            BACK_ENDS
                .iter()
                .any(|back_end| line.split_whitespace().next() == Some(*back_end))
        })
        .collect();
    assert!(
        built_of.is_empty(),
        "the driver is built of a back end: {built_of:?}"
    );
    Ok(())
}
