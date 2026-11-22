//! The runtime's erased witness of `Iterator` forwards every requirement of the runtime's
//! protocols as they are: a requirement added or changed there is written again by `pixi run
//! generate:erased-iterators`.

use std::path::Path;

#[path = "../src/erased_forwards.rs"]
mod erased_forwards;

#[test]
fn the_erased_iterator_forwards_the_runtimes_requirements_as_they_are() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let written = std::fs::read_to_string(root.join(erased_forwards::OUTPUT))
        .expect("the erased witness of `Iterator` is written");
    let current = erased_forwards::generate(&root).expect("the runtime's protocols are read");
    assert!(
        written == current,
        "the erased witness of `Iterator` is stale: run `pixi run generate:erased-iterators`"
    );
}
