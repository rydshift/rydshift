//! Island functions of a dependency without the standard library, reached from translated code:
//! what is written into that crate for the island names the standard library itself. One asks
//! whether a procedural macro is running, which links `proc_macro` into the island.

use fixtures_islands_no_std_dependency::{inside_macro, weigh};

pub fn main() {
    println!("weighed {}", weigh(b"island"));
    println!("weighed nothing {}", weigh(&[]));
    println!("inside a macro {}", inside_macro());
}
