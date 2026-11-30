//! A library packaged for SwiftPM: its manifest, and the module code imports it by. It depends
//! on the runtime's package by its registry identity, `rydshift.mirror`, as a TypeScript one
//! does on `@rydshift/mirror`, or, translated for a program that aborts on a panic, on the
//! runtime written for one, `rydshift.mirror-aborting`, which its output names; and on both
//! of its libraries, since a binding imports `RydshiftApple`, which the runtime has only on Apple's
//! platforms.

use std::path::{Path, PathBuf};

use rydshift_ir::backend::{Described, OutputFile, Package};
use rydshift_ir::host::swift::ApplePlatform;

use crate::paths::{ABORTING_RUNTIME, RUNTIME_FILE, package_module};

/// The registry identity of the runtime in which a panic unwinds.
const RUNTIME: &str = "rydshift.mirror";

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
    let sources = package
        .files
        .iter()
        .filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "swift")
        })
        .map(|file| format!("        {},", swift_string(&file.to_string_lossy())))
        .collect::<Vec<_>>()
        .join("\n");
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
                 .package(id: \"{runtime}\", from: \"{RUNTIME_VERSION}\"),\n\
             ],\n\
             targets: [\n\
                 .target(\n\
                     name: {module:?},\n\
                     dependencies: runtime,\n\
                     path: \".\",\n\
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
        let from =
            |identity: &str| format!(".package(id: \"{identity}\", from: \"{RUNTIME_VERSION}\")");
        assert!(unwinding.contains(&from("rydshift.mirror")));
        assert!(!unwinding.contains("rydshift.mirror-aborting"));
        let aborting = manifest(&[PathBuf::from("lib.swift"), PathBuf::from("runtime.txt")]);
        assert!(aborting.contains(&from("rydshift.mirror-aborting")));
        assert!(
            aborting.contains(
                ".product(name: \"RydshiftMirror\", package: \"rydshift.mirror-aborting\")"
            )
        );
        assert!(!aborting.contains("runtime.txt"));
    }
}
