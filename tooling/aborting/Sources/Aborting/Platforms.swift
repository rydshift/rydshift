import Foundation

/// What a module is type-checked for: one of the platforms the runtime builds for.
struct Platform: Hashable {
    let name: String
    let sdk: String
    let triple: String

    #if arch(arm64)
        static let architecture = "arm64"
    #else
        static let architecture = "x86_64"
    #endif

    static let macOS = Platform(
        name: "macos", sdk: "macosx", triple: "\(architecture)-apple-macosx15.0")
    static let iOS = Platform(
        name: "ios", sdk: "iphonesimulator", triple: "\(architecture)-apple-ios18.0-simulator")

    /// What a compile of a module of the runtime for it takes, as the runtime's build does:
    /// Swift 6 of a library, against the modules in `modules`.
    func arguments(_ module: String, modules: URL) throws -> [String] {
        [
            "-swift-version", "6", "-parse-as-library", "-module-name", module,
            "-Xfrontend", "-debug-diagnostic-names",
            "-target", triple, "-sdk", try sdkPath(), "-I", modules.path,
            "-j", String(ProcessInfo.processInfo.activeProcessorCount),
        ]
    }

    /// The SDK's path, as `xcrun` gives it.
    private func sdkPath() throws -> String {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/xcrun")
        process.arguments = ["--sdk", sdk, "--show-sdk-path"]
        let output = Pipe()
        process.standardOutput = output
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard process.terminationStatus == 0 else {
            throw Failure("xcrun did not give the \(sdk) SDK")
        }
        return String(decoding: data, as: UTF8.self)
            .trimmingCharacters(in: .whitespacesAndNewlines)
    }
}

/// A module of the runtime the tool writes the aborting form of.
struct Module {
    let name: String
    /// What it is type-checked for: between them, every clause of each `#if` it holds a `try`
    /// or a `throw` in is compiled.
    let platforms: [Platform]
    /// The conditions of the `#if`s whose clauses those platforms compile between them.
    let checkedConditions: Set<String>

    /// In the order each is built: the Apple runtime stands on the mirror.
    static let all = [
        Module(name: "RydshiftMirror", platforms: [.macOS, .iOS], checkedConditions: []),
        Module(
            name: "RydshiftApple", platforms: [.macOS, .iOS],
            checkedConditions: [
                "canImport(AppKit) && !targetEnvironment(macCatalyst)", "canImport(UIKit)",
            ]),
    ]
}
