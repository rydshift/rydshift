//! Writes rustc's layout of each generated type (`cases.rs`, `pixi run generate:layout-cases`),
//! one line each: its recipe, size, alignment, and the sizes of an option and of an option of an
//! option of it. The Swift runtime composes each recipe and must agree
//! (`pixi run test:layouts-swift`).

use std::io::{self, Write};

#[expect(
    dead_code,
    reason = "the oracle reads only the layouts of its types, and builds none"
)]
mod cases;

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    cases::write_cases(&mut out)?;
    out.flush()
}
