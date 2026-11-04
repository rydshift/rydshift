//! `aborting-sources <root>`: records the hash of what the aborting runtime was written from,
//! which `pixi run generate:aborting` runs after it writes it, and which the gate checks.

use std::path::Path;
use std::process::ExitCode;

#[path = "swift_source.rs"]
mod swift_source;

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1) else {
        eprintln!("usage: aborting-sources <repository root>");
        return ExitCode::FAILURE;
    };
    let root = Path::new(&root);
    let recorded = swift_source::inputs_hash(root).and_then(|hash| {
        std::fs::write(root.join(swift_source::RECORD), hash)
            .map_err(|error| format!("cannot write {}: {error}", swift_source::RECORD))
    });
    match recorded {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("aborting-sources: {error}");
            ExitCode::FAILURE
        }
    }
}
