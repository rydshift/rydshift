//! Covers: fixtures_dependent::bin::dependent_tool.
//! A binary of a package with dependencies reaches them as the package's library does.

use fixtures_dependency_base::Counter;

fn main() {
    let mut counter = Counter::new();
    counter.bump();
    println!("binary {}", counter.bump());
}
