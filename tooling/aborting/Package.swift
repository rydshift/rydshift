// swift-tools-version: 6.3
// Writes the runtime a program that aborts on a panic links: the runtime's sources with
// `throws(Panic)` taken out wherever no future's cancellation passes, then settled by what the
// compiler says of them.

import PackageDescription

let package = Package(
    name: "Aborting",
    platforms: [.macOS(.v15)],
    dependencies: [
        .package(url: "https://github.com/swiftlang/swift-syntax.git", exact: "604.0.0")
    ],
    targets: [
        .executableTarget(
            name: "Aborting",
            dependencies: [
                .product(name: "SwiftSyntax", package: "swift-syntax"),
                .product(name: "SwiftParser", package: "swift-syntax"),
            ],
            path: "Sources/Aborting"
        )
    ]
)
