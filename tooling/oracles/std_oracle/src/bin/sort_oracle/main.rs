//! Rust's own sorts, selection and binary heap, run natively on cases the runtime's ports replay
//! (`tooling/oracles/std_oracle/sorts.ts`). Each line is a case and what Rust did: which elements
//! it compared, in order, how the case ended, and where it left every element. A native program,
//! since the layout of the program the runtime stands in for is the host's, and a panic must unwind
//! to show what it leaves behind.

#[path = "../../oracle/comparisons.rs"]
mod comparisons;
mod elements;
mod heap;
mod sorts;
#[path = "../../oracle/support.rs"]
mod support;

use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    // The panics are what is tested; the cases say what each was.
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = BufWriter::new(io::stdout().lock());
    sorts::write_cases(&mut out)?;
    heap::write_cases(&mut out)?;
    out.flush()
}
