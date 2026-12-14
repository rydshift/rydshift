//! A library packaged for SwiftPM: its manifest, and the module code imports it by. It depends
//! on the runtime's package by its repository, `mirror-swift`, as a TypeScript one does on
//! `@rydshift/mirror`, or, translated for a program that aborts on a panic, on the runtime
//! written for one, `mirror-swift-aborting`, which its output names; and on both
//! of its libraries, since a binding imports `RydshiftApple`, which the runtime has only on Apple's
//! platforms. Where the library has an island, the C module that declares it is a target of the
//! package's, and the archive beside the code is what a program links: its own island, where rydshift
//! builds it one, holds the package's island functions, and the package's archive is then left out.

use std::path::{Path, PathBuf};

use rydshift_ir::backend::{Described, OutputFile, Package, REGISTRY_ENTRY};
use rydshift_ir::host::swift::ApplePlatform;

use crate::paths::{
    ABORTING_RUNTIME, ISLAND_MODULE_MAP, RUNTIME_FILE, island_module_of, package_module,
};

/// The package of the runtime in which a panic unwinds, which is named for its repository.
const RUNTIME: &str = "mirror-swift";

/// Where the repositories of the runtimes are.
const REPOSITORIES: &str = "https://github.com/rydshift";

/// The oldest version of the runtime a package of this back end's output runs on: the runtime is
/// released at the version the back end is.
const RUNTIME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What describes `package` to SwiftPM.
pub(crate) fn package(package: &Package<'_>) -> Result<Described, String> {
    let module = package_module(package.name);
    let runtime = if package
        .files
        .iter()
        .any(|file| file.as_path() == Path::new(RUNTIME_FILE))
    {
        ABORTING_RUNTIME
    } else {
        RUNTIME
    };
    let (compiled, kept): (Vec<&PathBuf>, Vec<&PathBuf>) = package.files.iter().partition(|file| {
        file.extension()
            .is_some_and(|extension| extension == "swift")
    });
    let sources = compiled
        .iter()
        .map(|file| format!("        {},", swift_string(&file.to_string_lossy())))
        .collect::<Vec<_>>()
        .join("\n");
    // The C module of what the code calls of the island is a target of its own.
    let headers = kept.iter().find_map(|file| {
        file.file_name()
            .is_some_and(|name| name == ISLAND_MODULE_MAP)
            .then(|| file.parent())
            .flatten()
    });
    let (island, linked) = headers.map_or_else(
        || (String::new(), "runtime".to_owned()),
        |headers| {
            let name = island_module_of(&module);
            (
                format!(
                    "        .systemLibrary(name: {name:?}, path: {}),\n",
                    swift_string(&headers.to_string_lossy())
                ),
                format!("runtime + [{name:?}]"),
            )
        },
    );
    // SwiftPM warns of a file of the target it is told nothing of.
    let excluded = kept
        .iter()
        .filter(|file| headers.is_none_or(|headers| !file.starts_with(headers)))
        .map(|file| file.as_path())
        .chain(headers)
        .map(|file| swift_string(&file.to_string_lossy()))
        .chain([swift_string(REGISTRY_ENTRY)])
        .collect::<Vec<_>>()
        .join(", ");
    // It stands on the runtime, so it runs where the runtime's oldest platforms do.
    let platforms = [
        ApplePlatform::Macos,
        ApplePlatform::Ios,
        ApplePlatform::Catalyst,
    ]
    .into_iter()
    .map(|platform| {
        let baseline = platform.baseline();
        format!(
            ".{}(\"{}.{}\")",
            platform.swift_name(),
            baseline.major,
            baseline.minor
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    let code = format!(
        "// swift-tools-version: 6.3\n\
         \n\
         import PackageDescription\n\
         \n\
         // Only Apple's platforms build `RydshiftApple`.\n\
         #if canImport(Darwin)\n\
         let runtime: [Target.Dependency] = [\n\
             .product(name: \"RydshiftMirror\", package: \"{runtime}\"),\n\
             .product(name: \"RydshiftApple\", package: \"{runtime}\"),\n\
         ]\n\
         #else\n\
         let runtime: [Target.Dependency] = [\n\
             .product(name: \"RydshiftMirror\", package: \"{runtime}\"),\n\
         ]\n\
         #endif\n\
         \n\
         let package = Package(\n\
             name: {module:?},\n\
             platforms: [{platforms}],\n\
             products: [\n\
                 .library(name: {module:?}, type: .static, targets: [{module:?}]),\n\
             ],\n\
             dependencies: [\n\
                 .package(url: \"{REPOSITORIES}/{runtime}.git\", from: \"{RUNTIME_VERSION}\"),\n\
             ],\n\
             targets: [\n\
         {island}\
                 .target(\n\
                     name: {module:?},\n\
                     dependencies: {linked},\n\
                     path: \".\",\n\
                     exclude: [{excluded}],\n\
                     sources: [\n\
         {sources}\n\
                     ]\n\
                 ),\n\
             ]\n\
         )\n"
    );
    Ok(Described {
        files: vec![OutputFile {
            path: PathBuf::from("Package.swift"),
            code,
        }],
        specifier: module,
    })
}

/// A Swift string literal for a generated file path.
fn swift_string(value: &str) -> String {
    format!("{:?}", value.replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rydshift_ir::backend::Package;

    use super::{RUNTIME_VERSION, package};

    fn manifest(files: &[PathBuf]) -> String {
        let described = package(&Package {
            name: "@scope/library",
            version: "0.1.0",
            license: None,
            files,
        })
        .unwrap_or_else(|error| panic!("the package is described: {error}"));
        described.files.into_iter().map(|file| file.code).collect()
    }

    #[test]
    fn a_library_depends_on_the_runtime_its_program_links() {
        let unwinding = manifest(&[PathBuf::from("lib.swift")]);
        let from = |package: &str| {
            format!(
                ".package(url: \"https://github.com/rydshift/{package}.git\", from: \"{RUNTIME_VERSION}\")"
            )
        };
        assert!(unwinding.contains(&from("mirror-swift")));
        assert!(!unwinding.contains("mirror-swift-aborting"));
        let aborting = manifest(&[PathBuf::from("lib.swift"), PathBuf::from("runtime.txt")]);
        assert!(aborting.contains(&from("mirror-swift-aborting")));
        assert!(
            aborting
                .contains(".product(name: \"RydshiftMirror\", package: \"mirror-swift-aborting\")")
        );
    }
}
