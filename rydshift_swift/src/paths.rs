//! Where each module of a crate is written, and the namespace it is in Swift.

use std::path::PathBuf;

use rydshift_ir::{Crate, CrateKind, Module};

/// The namespace of a crate's root module, which every module of the crate is in. No Rust item
/// can be named `crate`, so nothing the crate declares shadows it.
pub(crate) const ROOT: &str = "crate";

/// The names a top-level module's file takes one more underscore in place of.
pub(crate) const RESERVED: [&str; 3] = ["lib", "bin", "deps"];

/// The extension of a module's file.
pub(crate) const EXTENSION: &str = "swift";

/// The file a module is written to, relative to the output directory. A Swift module rejects
/// two files of one name, so a nested module's path is joined into one name.
pub(crate) fn module_file(krate: &Crate, module: &Module) -> PathBuf {
    let directory = match &krate.kind {
        CrateKind::Library => PathBuf::new(),
        CrateKind::Binary { .. } => PathBuf::from("bin").join(&krate.name),
    };
    let name = match module.path.as_slice() {
        [] => match &krate.kind {
            CrateKind::Library => return PathBuf::from(format!("lib.{EXTENSION}")),
            CrateKind::Binary { .. } => {
                return PathBuf::from("bin").join(format!("{}.{EXTENSION}", krate.name));
            }
        },
        [top] if RESERVED.contains(&top.trim_end_matches('_')) => format!("{top}_"),
        path => path.join("."),
    };
    directory.join(format!("{name}.{EXTENSION}"))
}

/// Where the island of a crate goes: a static library the Swift build links.
pub(crate) fn island_file(krate: &Crate) -> PathBuf {
    PathBuf::from(format!("lib{}.a", krate.name))
}

/// The Swift path of a module's namespace: `crate.a.b`.
pub(crate) fn namespace(module: &Module) -> Vec<String> {
    std::iter::once(ROOT.to_owned())
        .chain(module.path.iter().cloned())
        .collect()
}
