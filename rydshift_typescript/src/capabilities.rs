//! What TypeScript expresses, and what the back end does with the rest.

use std::collections::BTreeSet;

use rydshift_ir::backend::{
    Capabilities, CrateType, IslandArtifact, IslandHost, IslandSupport, IslandTarget, OptInHint,
};
use rydshift_ir::need::Need;

use super::CONVENTIONS;
use super::decisions::declared;

/// Whether the build may compile what TypeScript cannot express to WebAssembly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wasm {
    Disabled,
    Enabled,
}

fn without_wasm(need: Need) -> String {
    format!(
        "rydshift: Rust code too complex to compile without wasm ({}): opt in to wasm, or simplify the code or its dependencies",
        need.plural()
    )
}

/// TypeScript has values, references and calls, and nothing of memory: every need is set
/// aside, as a WebAssembly island when the build opted in.
pub(super) fn capabilities(wasm: Wasm) -> Capabilities {
    Capabilities {
        name: "typescript".to_owned(),
        conventions: CONVENTIONS,
        expresses: BTreeSet::new(),
        islands: match wasm {
            Wasm::Enabled => IslandSupport::Enabled(Box::new(IslandHost {
                target: wasm_target("wasm32-wasip1"),
                // The same, with atomics and a memory every thread shares.
                threaded: wasm_target("wasm32-wasip1-threads"),
            })),
            Wasm::Disabled => IslandSupport::OptIn(OptInHint {
                error: without_wasm,
                help: "set `wasm = true` in rydshift.toml, or pass `--wasm`",
            }),
        },
        decisions: declared(),
    }
}

/// An island compiled for the WASI target `triple`. Its standard library reaches the host for
/// output, time and the environment, and is compiled to unwind, since the target's own aborts.
/// What the crate declares and nothing defines is asked of the host, which the check of the
/// island's imports then names. A binary's island is called into and does not run its `main`:
/// it is built as one that initialises itself and waits.
pub(super) fn wasm_target(triple: &str) -> IslandTarget {
    let undefined = "-Clink-arg=--allow-undefined".to_owned();
    IslandTarget {
        triple: triple.to_owned(),
        pointer_width: 32,
        build_std: true,
        library: IslandArtifact {
            crate_type: Some(CrateType::Cdylib),
            flags: vec![undefined.clone()],
            prefix: String::new(),
            suffix: ".wasm".to_owned(),
        },
        binary: IslandArtifact {
            crate_type: None,
            flags: vec![undefined, "-Zwasi-exec-model=reactor".to_owned()],
            prefix: String::new(),
            suffix: ".wasm".to_owned(),
        },
    }
}
