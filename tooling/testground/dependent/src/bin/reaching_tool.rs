//! Covers: fixtures_dependent::bin::dependent_tool.
//! A binary of a package with dependencies reaches them as the package's library does, and the
//! library itself beside a module of its own of the library's name.

use fixtures_dependency_base::Counter;

/// A module of the library's name, which hides the library where Rust does not say `::`.
mod testground_dependent {
    pub fn named() -> &'static str {
        "the binary's module"
    }
}

fn main() {
    let mut counter = Counter::new();
    counter.bump();
    println!("binary {}", counter.bump());
    println!(
        "{} beside {}",
        testground_dependent::named(),
        ::testground_dependent::reexports_beside::outer::name()
    );
}
