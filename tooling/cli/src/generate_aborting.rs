//! `generate-aborting <root>`: writes each part of the aborting runtime that is stale with the
//! rewriter in `tooling/aborting`, and records the hash the gate checks.

use std::path::Path;
use std::process::{Command, ExitCode};

#[path = "swift_source.rs"]
mod swift_source;

use swift_source::Part;

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1) else {
        eprintln!("usage: generate-aborting <repository root>");
        return ExitCode::FAILURE;
    };
    let root = Path::new(&root);
    for part in Part::ALL {
        if let Err(error) = generate(part, root) {
            eprintln!("generate-aborting: {}: {error}", part.name());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// Writes `part`, where it is stale, and records it as it then is.
fn generate(part: Part, root: &Path) -> Result<(), String> {
    if part.is_current(root)? {
        println!("aborting: {} current", part.name());
        return Ok(());
    }
    let sources = part.sources_hash(root)?;
    let status = Command::new("swift")
        .args(["run", "--package-path", "tooling/aborting"])
        .args(["--scratch-path", "target/swift/aborting"])
        .args(["-c", "release", "Aborting"])
        .arg(root)
        .arg(part.name())
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run swift: {error}"))?;
    if !status.success() {
        return Err(format!("the rewriter failed: {status}"));
    }
    let record = part.record(root);
    std::fs::write(&record, part.written_hash(root, sources)?)
        .map_err(|error| format!("cannot write {}: {error}", record.display()))
}
