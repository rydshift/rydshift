//! What TypeScript expresses, and what the back end does with the rest.

use std::collections::BTreeSet;

use rydshift_ir::backend::{Capabilities, IslandHost, IslandSupport, IslandTarget, OptInHint};
use rydshift_ir::need::Need;

use super::CONVENTIONS;
use super::decisions::declared;
use super::runtime::island::host_imports;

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
            Wasm::Enabled => IslandSupport::Enabled(IslandHost {
                target: IslandTarget::Wasm32Wasip1,
                threaded: IslandTarget::Wasm32Wasip1Threads,
                provides: host_imports(),
            }),
            Wasm::Disabled => IslandSupport::OptIn(OptInHint {
                error: without_wasm,
                help: "set `wasm = true` in rydshift.toml, or pass `--wasm`",
            }),
        },
        decisions: declared(),
    }
}
