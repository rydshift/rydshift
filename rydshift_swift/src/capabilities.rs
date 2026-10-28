//! What Swift expresses, and what the back end does with the rest.

use std::collections::BTreeSet;

use rydshift_ir::backend::{Capabilities, IslandSupport, OptInHint};
use rydshift_ir::host::HostPlatform;
use rydshift_ir::plugin::{IR_VERSION, Islands};

use super::CONVENTIONS;
use super::decisions::declared;

/// The platforms whose bindings Swift calls: Apple's.
pub(crate) fn hosts() -> BTreeSet<HostPlatform> {
    BTreeSet::from([HostPlatform::Apple])
}

/// Swift has values, references and calls; what Rust does with memory itself is not yet
/// translated, and the back end hosts no islands, so every need is an error.
pub(super) fn capabilities(islands: Islands) -> Result<Capabilities, String> {
    match islands {
        Islands::Enabled => Err(
            "rydshift: the Swift back end hosts no islands: build without `--islands`, and \
             without `islands = true` in rydshift.toml"
                .to_owned(),
        ),
        Islands::Disabled => Ok(Capabilities {
            name: "swift".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            ir_version: IR_VERSION.to_owned(),
            conventions: CONVENTIONS,
            expresses: BTreeSet::new(),
            islands: IslandSupport::OptIn(OptInHint {
                error: "rydshift: the Swift back end cannot translate this Rust ({need}): \
                        simplify the code or its dependencies"
                    .to_owned(),
                help: "an island, which rustc compiles, is not hosted by the Swift back end"
                    .to_owned(),
            }),
            hosts: hosts(),
            decisions: declared(),
        }),
    }
}
