// swift-tools-version: 6.3
// The runtime of a program that aborts on a panic: `mirror/swift`'s modules, of the same names,
// with `throws(Panic)` taken out wherever no future's cancellation passes, so that a call pays
// for no error it cannot throw. `pixi run generate:aborting` writes its sources from
// `mirror/swift`'s; change those instead.

import PackageDescription

let package = Package(
    name: "RydshiftMirror",
    platforms: [.macOS(.v15), .iOS(.v18), .macCatalyst(.v18)],
    products: [
        .library(name: "RydshiftMirror", type: .static, targets: ["RydshiftMirror"]),
        .library(name: "RydshiftApple", type: .static, targets: ["RydshiftApple"]),
    ],
    targets: [
        .target(name: "RydshiftMirror", path: "Sources/RydshiftMirror"),
        .target(
            name: "RydshiftApple", dependencies: ["RydshiftMirror"], path: "Sources/RydshiftApple"),
        // The runtime's tests that observe no panic, which a runtime that aborts on one runs alike.
        .testTarget(
            name: "RydshiftMirrorTests",
            dependencies: ["RydshiftMirror"],
            path: "Tests/RydshiftMirrorTests"
        ),
    ]
)
