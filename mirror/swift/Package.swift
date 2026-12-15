// swift-tools-version: 6.3
// The runtime generated Swift imports: Rust's standard library, as the program uses it. The
// manifest is 6.3's, which Xcode's own package manager reads; the toolchain that compiles it is
// the one `.swift-version` pins.

import PackageDescription

// What a translation that calls Apple's frameworks stands on, the proofs and the bridges, which
// only Apple's platforms build.
#if canImport(Darwin)
    let appleProducts: [Product] = [
        .library(name: "RydshiftApple", type: .static, targets: ["RydshiftApple"])
    ]
    let appleTargets: [Target] = [
        .target(
            name: "RydshiftApple", dependencies: ["RydshiftMirror"], path: "Sources/RydshiftApple")
    ]
#else
    let appleProducts: [Product] = []
    let appleTargets: [Target] = []
#endif

let package = Package(
    name: "RydshiftMirror",
    platforms: [.macOS(.v15), .iOS(.v18), .macCatalyst(.v18)],
    products: [
        .library(name: "RydshiftMirror", type: .static, targets: ["RydshiftMirror"]),
    ] + appleProducts,
    targets: appleTargets + [
        // What Linux's C library declares only for GNU's extensions, which the mirror calls there,
        // and what a forked child calls on every platform.
        .target(name: "RydshiftSystem", path: "Sources/RydshiftSystem"),
        .target(name: "RydshiftMirror", dependencies: ["RydshiftSystem"], path: "Sources/RydshiftMirror"),
        // Replays Rust's text of floats, which `tooling/oracles/std_oracle`'s
        // `float_text_oracle` writes.
        .executableTarget(
            name: "FloatText", dependencies: ["RydshiftMirror"], path: "Oracles/FloatText"),
        // Replays Rust's own libm, which `tooling/oracles/std_oracle`'s `float_math_oracle`
        // computes with.
        .executableTarget(
            name: "FloatMath", dependencies: ["RydshiftMirror"], path: "Oracles/FloatMath"),
        // What the replays of `tooling/oracles/std_oracle`'s oracles share: the comparisons and
        // the tally.
        .target(name: "OracleSupport", dependencies: ["RydshiftMirror"], path: "Oracles/Support"),
        // Replays Rust's sorts, selection and binary heap, which `sort_oracle` writes.
        .executableTarget(
            name: "Sorts", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/Sorts"),
        // Composes the layouts of the types `layout_oracle` writes, as rustc lays them out.
        .executableTarget(
            name: "Layouts", dependencies: ["RydshiftMirror"], path: "Oracles/Layouts"),
        // Replays Rust's `BTreeMap` and `BTreeSet`, which `btree_oracle` writes.
        .executableTarget(
            name: "BTrees", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/BTrees"),
        // Rust's vector capacities, piped from `vec_oracle`: each case replayed on the runtime's.
        .executableTarget(
            name: "Vectors", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/Vectors"),
        // Rust's deque layouts, piped from `deque_oracle`: each case replayed on the runtime's.
        .executableTarget(
            name: "Deques", dependencies: ["RydshiftMirror", "OracleSupport"], path: "Oracles/Deques"),
        .testTarget(
            name: "RydshiftMirrorTests",
            dependencies: ["RydshiftMirror"],
            path: "Tests/RydshiftMirrorTests"
        ),
    ]
)
