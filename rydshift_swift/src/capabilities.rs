//! What Swift expresses, and what the back end does with the rest.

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

/// The platforms whose bindings Swift calls: Apple's.
pub(crate) fn hosts() -> BTreeSet<HostPlatform> {
    BTreeSet::from([HostPlatform::Apple])
}

/// The needs Swift expresses: layout queries and threads, Swift's own.
pub(crate) fn expressed() -> BTreeSet<Need> {
    BTreeSet::from([Need::LayoutQuery, Need::Threads])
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
                let target = native_target()?;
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

/// An island compiled for the Mac the program is built on, as a static library the Swift
/// program links and calls through the C ABI. Its standard library is the target's own, which
/// unwinds. A binary's island is compiled as a static library too: Swift's `@main` runs it.
pub(crate) fn native_target() -> Result<IslandTarget, String> {
    let triple = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        (os, arch) => {
            return Err(format!(
                "rydshift: the Swift back end hosts islands on macOS on x86_64 and aarch64, and this is {os} on {arch}"
            ));
        }
    };
    Ok(apple_target(triple))
}

/// The island of the Mac `triple` names, a static library the Swift program links.
pub(crate) fn apple_target(triple: &str) -> IslandTarget {
    let archive = IslandArtifact {
        crate_type: Some(CrateType::Staticlib),
        flags: Vec::new(),
        prefix: "lib".to_owned(),
        suffix: ".a".to_owned(),
    };
    IslandTarget {
        triple: triple.to_owned(),
        pointer_width: 64,
        widens: None,
        build_std: false,
        library: archive.clone(),
        binary: archive,
    }
}
