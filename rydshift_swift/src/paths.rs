//! Where each module of a crate is written, and the namespace it is in Swift.

use std::path::PathBuf;

use rydshift_ir::{Crate, CrateKind, Module, Origin};

/// The namespace of a crate's root module, which every module of the crate is in. No Rust item
/// can be named `crate`, so nothing the crate declares shadows it.
pub(crate) const ROOT: &str = "crate";

/// The names a top-level module's file takes one more underscore in place of.
pub(crate) const RESERVED: [&str; 3] = ["lib", "bin", "deps"];

/// The extension of a module's file.
pub(crate) const EXTENSION: &str = "swift";

/// The directory the dependencies a build generates are in, each in one of its own.
pub(crate) const DEPS: &str = "deps";

/// The file that makes a directory of the output a crate's C module, through which its code
/// calls into an island.
pub(crate) const ISLAND_MODULE_MAP: &str = "module.modulemap";

/// The Swift module a crate's code is in: the package's is named as its crate, and a dependency's
/// for its directory (`either-1.15.0` is `either_1_15_0`), so two versions of one crate are two
/// modules. A published translation is named from its registry specifier, as the build that packages
/// it names it.
pub(crate) fn swift_module(name: &str, origin: &Origin) -> Result<String, String> {
    match origin {
        Origin::Package { published: None } => Ok(name.to_owned()),
        Origin::Dependency { directory } => Ok(dependency_module(directory)),
        Origin::Published(release)
        | Origin::Package {
            published: Some(release),
        } => Ok(package_module(&release.specifier)),
    }
}

/// The valid Swift module derived from a registry package name or specifier. `Rydshift_` keeps
/// an empty name, a leading digit and a Swift keyword valid; every other non-ASCII-alphanumeric
/// character becomes an underscore.
pub(crate) fn package_module(specifier: &str) -> String {
    let name: String = specifier
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();
    format!("Rydshift_{name}")
}

/// The Swift module of the dependency in `directory` of the output's `deps`.
pub(crate) fn dependency_module(directory: &str) -> String {
    directory
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

/// The file a module is written to, relative to the output directory. A Swift module rejects
/// two files of one name, so a nested module's path is joined into one name.
pub(crate) fn module_file(krate: &Crate, module: &Module) -> PathBuf {
    let directory = match (&krate.origin, &krate.kind) {
        (Origin::Dependency { directory }, _) => PathBuf::from(DEPS).join(directory),
        (Origin::Package { .. } | Origin::Published(_), CrateKind::Library) => PathBuf::new(),
        (Origin::Package { .. } | Origin::Published(_), CrateKind::Binary { .. }) => {
            PathBuf::from("bin").join(&krate.name)
        }
    };
    let name = match module.path.as_slice() {
        [] => return root_file(krate),
        [top] if RESERVED.contains(&top.trim_end_matches('_')) => format!("{top}_"),
        path => path.join("."),
    };
    directory.join(format!("{name}.{EXTENSION}"))
}

/// The file a crate's root module is written to.
fn root_file(krate: &Crate) -> PathBuf {
    match &krate.kind {
        CrateKind::Library => match &krate.origin {
            Origin::Dependency { directory } => PathBuf::from(DEPS)
                .join(directory)
                .join(format!("lib.{EXTENSION}")),
            Origin::Package { .. } | Origin::Published(_) => {
                PathBuf::from(format!("lib.{EXTENSION}"))
            }
        },
        CrateKind::Binary { .. } => {
            PathBuf::from("bin").join(format!("{}.{EXTENSION}", krate.name))
        }
    }
}

/// The file, at the root of a program's output, that names the runtime package it links where
/// it is not the one that unwinds: a program that aborts on a panic links `ABORTING_RUNTIME`.
pub(crate) const RUNTIME_FILE: &str = "runtime.txt";

/// The package of the runtime of a program that aborts on a panic, which is named for its
/// repository.
pub(crate) const ABORTING_RUNTIME: &str = "mirror-swift-aborting";

/// Where the island of a crate goes, beside its root file: a static library the Swift program
/// links. A dependency's island functions are in the program's island, and it has none.
pub(crate) fn island_file(krate: &Crate) -> PathBuf {
    root_file(krate).with_file_name(format!("{}.island.a", krate.name))
}

/// The directory of the C module that declares what a crate's generated code calls of its
/// island, beside its root file.
pub(crate) fn island_header_directory(krate: &Crate) -> PathBuf {
    root_file(krate).with_file_name(format!("{}.island", krate.name))
}

/// The C module a crate's generated code imports the exports of its island from.
pub(crate) fn island_module(krate: &Crate) -> Result<String, String> {
    swift_module(&krate.name, &krate.origin).map(|module| island_module_of(&module))
}

/// The C module of the island of the crate whose Swift module is `module`.
pub(crate) fn island_module_of(module: &str) -> String {
    format!("RydshiftIsland_{module}")
}

/// The Swift path of a module's namespace: `crate.a.b`.
pub(crate) fn namespace(module: &Module) -> Vec<String> {
    std::iter::once(ROOT.to_owned())
        .chain(module.path.iter().cloned())
        .collect()
}
