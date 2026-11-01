//! A library packaged for SwiftPM: its manifest, and the module code imports it by. It depends
//! on the runtime's package by its registry identity, `rydshift.mirror`, as a TypeScript one
//! does on `@rydshift/mirror`, and on both its libraries, since a binding imports `RydshiftApple`.

use std::path::PathBuf;

use rydshift_ir::backend::{Described, OutputFile, Package};
use rydshift_ir::host::swift::ApplePlatform;

use crate::paths::package_module;

/// What describes `package` to SwiftPM.
pub(crate) fn package(package: &Package<'_>) -> Result<Described, String> {
    let module = package_module(package.name);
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
         let package = Package(\n\
             name: {module:?},\n\
             platforms: [{platforms}],\n\
             products: [\n\
                 .library(name: {module:?}, type: .static, targets: [{module:?}]),\n\
             ],\n\
             dependencies: [\n\
                 .package(id: \"rydshift.mirror\", from: \"0.1.0\"),\n\
             ],\n\
             targets: [\n\
                 .target(\n\
                     name: {module:?},\n\
                     dependencies: [\n\
                         .product(name: \"RydshiftMirror\", package: \"rydshift.mirror\"),\n\
                         .product(name: \"RydshiftApple\", package: \"rydshift.mirror\"),\n\
                     ],\n\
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
