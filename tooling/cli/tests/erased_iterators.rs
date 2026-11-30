//! The runtime's erased witness of `Iterator`, its iterator of another's items read as another
//! type, and its recasting witnesses forward every requirement of the runtime's protocols as they
//! are: a requirement added or changed there is written again by
//! `pixi run generate:erased-iterators`.

use std::path::Path;

#[path = "../src/erased_forwards/mod.rs"]
mod erased_forwards;

#[test]
fn the_erased_iterators_forward_the_runtimes_requirements_as_they_are() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let current = erased_forwards::generate(&root).expect("the runtime's protocols are read");
    for (output, current) in erased_forwards::OUTPUTS.iter().zip(current) {
        let written = std::fs::read_to_string(root.join(output))
            .unwrap_or_else(|error| panic!("{output} is written: {error}"));
        assert!(
            written == current,
            "{output} is stale: run `pixi run generate:erased-iterators`"
        );
    }
}
