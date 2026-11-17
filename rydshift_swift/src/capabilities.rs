//! What Swift expresses, and what the back end does with the rest.

use std::collections::BTreeSet;

use rydshift_ir::backend::{
    Capabilities, IslandHost, IslandMemory, IslandSupport, LayoutHanding, OptInHint,
};
use rydshift_ir::host::HostPlatform;
use rydshift_ir::need::{Need, OverriddenMethod};
use rydshift_ir::plugin::{IR_VERSION, Islands};

use super::CONVENTIONS;
use super::decisions::declared;
use super::island::native::Native;

/// The platforms whose bindings Swift calls: Apple's.
pub(crate) fn hosts() -> BTreeSet<HostPlatform> {
    BTreeSet::from([HostPlatform::Apple])
}

/// The needs Swift expresses: layout queries and threads, Swift's own, and each provided
/// iterator method a protocol of the runtime's iterator witnesses requires, which an impl's own
/// meets and generic code reaches through the witness.
pub(crate) fn expressed() -> BTreeSet<Need> {
    [Need::LayoutQuery, Need::Threads]
        .into_iter()
        .chain(
            [
                OverriddenMethod::SizeHint,
                OverriddenMethod::Count,
                OverriddenMethod::Last,
                OverriddenMethod::Nth,
                OverriddenMethod::Fold,
                OverriddenMethod::TryFold,
                OverriddenMethod::ForEach,
                OverriddenMethod::Any,
                OverriddenMethod::All,
                OverriddenMethod::Find,
                OverriddenMethod::Position,
                OverriddenMethod::FindMap,
                OverriddenMethod::Reduce,
                OverriddenMethod::MaxBy,
                OverriddenMethod::MinBy,
                OverriddenMethod::NthBack,
                OverriddenMethod::Rfold,
                OverriddenMethod::TryRfold,
                OverriddenMethod::Len,
            ]
            .map(Need::ProvidedOverride),
        )
        .collect()
}

/// Swift has values, references, calls, layouts and threads of its own. Every other need is set
/// aside as an island rustc compiles for the machine the program runs on when the build opted in.
pub(super) fn capabilities(islands: Islands) -> Result<Capabilities, String> {
    Ok(Capabilities {
        name: "swift".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        ir_version: IR_VERSION.to_owned(),
        conventions: CONVENTIONS,
        expresses: expressed(),
        layouts: LayoutHanding::Composed,
        islands: match islands {
            Islands::Enabled => {
                let target = Native::host()?.target();
                IslandSupport::Enabled(Box::new(IslandHost {
                    // A native island runs threads as any native code does.
                    threaded: target.clone(),
                    target,
                    // Linked into the program, it borrows a slice where the program holds it.
                    memory: IslandMemory::Shared,
                }))
            }
            Islands::Disabled => IslandSupport::OptIn(OptInHint {
                error: "rydshift: the Swift back end cannot translate this Rust ({need}): opt in \
                        to islands, or simplify the code or its dependencies"
                    .to_owned(),
                help: "set `islands = true` in rydshift.toml, or pass `--islands`".to_owned(),
            }),
        },
        hosts: hosts(),
        decisions: declared(),
    })
}
