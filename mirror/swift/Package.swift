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
        // What the replays of `mirror/kernel`'s oracles share: the comparisons and the tally.
        .target(name: "OracleSupport", dependencies: ["RydshiftMirror"], path: "Oracles/Support"),
        // Replays Rust's sorts, selection and binary heap, which `sort_oracle` writes.
        .executableTarget(
            name: "Sorts", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/Sorts"),
        // Replays Rust's `BTreeMap` and `BTreeSet`, which `btree_oracle` writes.
        .executableTarget(
            name: "BTrees", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/BTrees"),
        .testTarget(
            name: "RydshiftMirrorTests",
            dependencies: ["RydshiftMirror"],
            path: "Tests/RydshiftMirrorTests"
        ),
    ]
)
