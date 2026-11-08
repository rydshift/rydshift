//! What TypeScript expresses, and what the back end does with the rest.

use std::collections::BTreeSet;

use rydshift_ir::backend::{
    Capabilities, CrateType, IslandArtifact, IslandHost, IslandMemory, IslandSupport, IslandTarget,
    LayoutHanding, OptInHint,
};
use rydshift_ir::host::HostPlatform;
use rydshift_ir::need::Need;
use rydshift_ir::plugin::{IR_VERSION, Islands};

use super::CONVENTIONS;
use super::decisions::declared;

/// The platforms whose bindings TypeScript calls: the web's.
pub(crate) fn hosts() -> BTreeSet<HostPlatform> {
    BTreeSet::from([HostPlatform::Web])
}

/// The needs TypeScript expresses.
pub(crate) fn expressed() -> BTreeSet<Need> {
    BTreeSet::from([Need::LayoutQuery])
}

/// TypeScript has values, references, calls and rustc-composed layouts. Every other need is set
/// aside as a WebAssembly island when the build opted in.
pub(super) fn capabilities(islands: Islands) -> Capabilities {
    Capabilities {
        name: "typescript".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        ir_version: IR_VERSION.to_owned(),
        conventions: CONVENTIONS,
        expresses: expressed(),
        // Generic code composes rustc's layout recipe from the layouts it is handed.
        layouts: LayoutHanding::Composed,
        islands: match islands {
            Islands::Enabled => IslandSupport::Enabled(Box::new(IslandHost {
                target: wasm_target("wasm32-wasip1"),
                // The same, with atomics and a memory every thread shares.
                threaded: wasm_target("wasm32-wasip1-threads"),
                // A WebAssembly module has a memory of its own, which values are copied into.
                memory: IslandMemory::Apart,
            })),
            Islands::Disabled => IslandSupport::OptIn(OptInHint {
                error: "rydshift: Rust code too complex to compile without wasm ({need}): opt in to wasm, or simplify the code or its dependencies".to_owned(),
                help: "set `islands = true` in rydshift.toml, or pass `--islands`".to_owned(),
            }),
        },
        hosts: hosts(),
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
