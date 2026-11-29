//! Rust's `BTreeMap` and `BTreeSet`, run natively on cases the runtime's port replays
//! (`tooling/oracles/std_oracle/btrees.ts`). Each line is a case: the operations it ran and what
//! each gave, which keys its comparisons compared, in order, with the ids of what its drops
//! dropped, how it ended and what the collection held. Which keys a search compares follows the
//! shape of the tree, so a replay that compares the same keys holds a tree of the same shape.

#[path = "../../oracle/comparisons.rs"]
mod comparisons;
mod keys;
mod maps;
mod sets;
#[path = "../../oracle/support.rs"]
mod support;

use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    // The panics are what is tested; the cases say what each was.
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = BufWriter::new(io::stdout().lock());
    // What a map built from pairs sorts, and a set built from elements.
    writeln!(
        out,
        "layout|{}|{}",
        size_of::<(keys::Key, keys::Value)>(),
        size_of::<keys::Key>()
    )?;
    maps::write_cases(&mut out)?;
    sets::write_cases(&mut out)?;
    out.flush()
}
