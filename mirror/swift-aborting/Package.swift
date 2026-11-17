// swift-tools-version: 6.3
// The runtime of a program that aborts on a panic: `mirror/swift`'s modules, of the same names,
// with `throws(Panic)` taken out wherever no future's cancellation passes, so that a call pays
// for no error it cannot throw. `pixi run generate:aborting` writes its sources from
// `mirror/swift`'s; change those instead.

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
        // What Linux's C library declares only for GNU's extensions, which the mirror calls there.
        .target(name: "RydshiftSystem", path: "Sources/RydshiftSystem"),
        .target(name: "RydshiftMirror", dependencies: ["RydshiftSystem"], path: "Sources/RydshiftMirror"),
        // The runtime's tests that observe no panic, which a runtime that aborts on one runs alike.
        .testTarget(
            name: "RydshiftMirrorTests",
            dependencies: ["RydshiftMirror"],
            path: "Tests/RydshiftMirrorTests"
        ),
    ]
)
