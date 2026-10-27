// swift-tools-version: 6.4
// The runtime generated Swift imports: Rust's standard library, as the program uses it.

import PackageDescription

let package = Package(
    name: "RydshiftMirror",
    platforms: [.macOS(.v15)],
    products: [
        .library(name: "RydshiftMirror", type: .static, targets: ["RydshiftMirror"]),
    ],
    targets: [
        .target(name: "RydshiftMirror", path: "Sources/RydshiftMirror"),
        // Replays Rust's text of floats, which `mirror/kernel`'s `float_text_oracle` writes.
        .executableTarget(
            name: "FloatText", dependencies: ["RydshiftMirror"], path: "Oracles/FloatText"),
        .testTarget(
            name: "RydshiftMirrorTests",
            dependencies: ["RydshiftMirror"],
            path: "Tests/RydshiftMirrorTests"
        ),
    ]
)
