//! `erased-iterators <root>`: writes the runtime's erased witness of `Iterator`, its iterator of
//! another's items read as another type, and its recasting witnesses, `Iterator`'s among them, from
//! the runtime's protocols as they are (`erased_forwards/`), which
//! `pixi run generate:erased-iterators` runs, and which the gate checks is current.

use std::path::Path;
use std::process::ExitCode;

#[path = "erased_forwards/mod.rs"]
mod erased_forwards;

fn main() -> ExitCode {
    let Some(root) = std::env::args().nth(1) else {
        eprintln!("usage: erased-iterators <repository root>");
        return ExitCode::FAILURE;
    };
    let root = Path::new(&root);
    let written = erased_forwards::generate(root).and_then(|texts| {
        erased_forwards::OUTPUTS
            .iter()
            .zip(texts)
            .try_for_each(|(output, text)| {
                std::fs::write(root.join(output), text)
                    .map_err(|error| format!("cannot write {output}: {error}"))
            })
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erased-iterators: {error}");
            ExitCode::FAILURE
        }
    }
}
