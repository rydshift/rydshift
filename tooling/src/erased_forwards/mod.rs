//! What `pixi run generate:erased-iterators` writes: the runtime's erased witness of `Iterator`
//! (`ErasedIterator`), whose every requirement, of `IteratorWitness` and of
//! `IteratorProvidedWitness`, opens the impl's witness and calls its own (`erased.rs`), and the
//! runtime's `Iterator` of another's items read as another type (`RecastItems`), whose every
//! requirement calls that one's (`recast.rs`), and the runtime's recasting witnesses of the
//! standard library's traits, which convert each value through a recaster, `Iterator`'s among
//! them (`recasting/`). The
//! requirements are read from the runtime's protocols as they are, so a requirement added there
//! is forwarded once the generator runs again, and the gate fails until it does.

mod erased;
mod parse;
mod recast;
mod recasting;
mod types;

use std::path::Path;

use parse::{declarations, parse, protocol_body};

/// Where each file is written, below the repository's root: the erased witness, the iterator of
/// items read as another type, the recasting witnesses, and the recasting witness of `Iterator`.
pub const OUTPUTS: [&str; 4] = [
    "mirror/swift/Sources/RydshiftMirror/lang/erased/ErasedIterators.swift",
    "mirror/swift/Sources/RydshiftMirror/lang/erased/RecastItems.swift",
    recasting::OUTPUT,
    recasting::ITERATOR_OUTPUT,
];

/// Each protocol whose requirements the erased witness forwards: its file below the root and the
/// line that opens its declaration.
const PROTOCOLS: [(&str, &str); 2] = [
    (
        "mirror/swift/Sources/RydshiftMirror/iter/IteratorWitness.swift",
        "public protocol IteratorWitness<Item>: IteratorProvidedWitness {",
    ),
    (
        "mirror/swift/Sources/RydshiftMirror/iter/Provided.swift",
        "public protocol IteratorProvidedWitness {",
    ),
];

/// The generic parameter each forward opens the impl's witness as.
const OPENED: &str = "Opened";

/// Each file of `OUTPUTS`, in their order, from the runtime's protocols below `root`.
pub fn generate(root: &Path) -> Result<[String; 4], String> {
    let mut erased = erased::HEADER.to_owned();
    let mut recast = recast::HEADER.to_owned();
    for (file, opening) in PROTOCOLS {
        let source = std::fs::read_to_string(root.join(file))
            .map_err(|error| format!("cannot read {file}: {error}"))?;
        for declaration in declarations(protocol_body(&source, opening)?) {
            let requirement = parse(&declaration)?;
            erased.push('\n');
            erased.push_str(&erased::forward(&requirement)?);
            recast.push('\n');
            recast.push_str(&recast::forward(&requirement)?);
        }
    }
    erased.push_str("}\n");
    recast.push_str("}\n");
    let (recasting, iterator) = recasting::generate(root)?;
    Ok([erased, recast, recasting, iterator])
}
