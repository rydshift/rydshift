//! `erased-iterators <root>`: writes the runtime's erased witness of `Iterator` from the
//! runtime's protocols as they are (`erased_forwards.rs`), which `pixi run
//! generate:erased-iterators` runs, and which the gate checks is current.

use std::path::Path;
use std::process::ExitCode;

#[path = "erased_forwards.rs"]
mod erased_forwards;

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1) else {
        eprintln!("usage: erased-iterators <repository root>");
        return ExitCode::FAILURE;
    };
    let root = Path::new(&root);
    let written = erased_forwards::generate(root).and_then(|text| {
        std::fs::write(root.join(erased_forwards::OUTPUT), text)
            .map_err(|error| format!("cannot write {}: {error}", erased_forwards::OUTPUT))
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erased-iterators: {error}");
            ExitCode::FAILURE
        }
    }
}
