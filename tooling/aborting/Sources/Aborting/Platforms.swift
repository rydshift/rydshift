import Foundation

/// Caches `xcrun --show-sdk-path` lookups across type-check rounds.
final class SdkCache {
    private var paths: [String: String] = [:]
    private var pluginArguments: [String]?

    func path(for sdk: String) throws -> String {
        if let cached = paths[sdk] {
            return cached
        }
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
        let resolved = String(decoding: data, as: UTF8.self)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        paths[sdk] = resolved
        return resolved
    }

    /// `-frontend` does not load the macros the driver does. `TaskLocal` is one, and a
    /// primary-file typecheck reports it missing.
    func macroPluginArguments() throws -> [String] {
        if let pluginArguments {
            return pluginArguments
        }
        let text = try captured(["swiftc", "-print-target-info"])
        guard let resource = jsonString("runtimeResourcePath", in: text) else {
            throw Failure("swiftc did not give its resource path")
        }
        let host = URL(fileURLWithPath: resource).appending(path: "host")
        #if canImport(Darwin)
            let server = "libSwiftInProcPluginServer.dylib"
        #else
            let server = "libSwiftInProcPluginServer.so"
        #endif
        let arguments = [
            "-plugin-path", host.appending(path: "plugins").path,
            "-in-process-plugin-server-path", host.appending(path: server).path,
        ]
        pluginArguments = arguments
        return arguments
    }
}

/// What a module is type-checked for: one of the platforms the runtime builds for, an Apple one
/// by its SDK, or the host where it has none.
struct Platform: Hashable {
    let name: String
    let sdk: String?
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
    static let linux = Platform(name: "linux", sdk: nil, triple: "\(architecture)-unknown-linux-gnu")

    /// What a compile of a module of the runtime for it takes, as the runtime's build does:
    /// Swift 6 of a library, against the modules in `modules` and the C target `root` holds,
    /// which the mirror imports where Glibc lacks what it calls.
    func arguments(_ module: String, modules: URL, root: URL, sdks: SdkCache) throws -> [String] {
        let system = root.appending(path: "mirror/swift/Sources/RydshiftSystem/include")
        let sdk = try sdk.map { sdk in ["-sdk", try sdks.path(for: sdk)] } ?? []
        return [
            "-swift-version", "6", "-parse-as-library", "-module-name", module,
            "-Xfrontend", "-debug-diagnostic-names",
            "-target", triple, "-I", modules.path, "-I", system.path,
            "-Xcc", "-fmodule-map-file=\(system.appending(path: "module.modulemap").path)",
            "-j", String(ProcessInfo.processInfo.activeProcessorCount),
        ] + sdk
    }

    /// Arguments for `swiftc -frontend -typecheck` with `-primary-file` scoping.
    func frontendArguments(
        _ module: String, modules: URL, root: URL, sdks: SdkCache
    ) throws -> [String] {
        let system = root.appending(path: "mirror/swift/Sources/RydshiftSystem/include")
        let sdk = try sdk.map { sdk in ["-sdk", try sdks.path(for: sdk)] } ?? []
        return [
            "-frontend", "-typecheck",
            "-swift-version", "6", "-parse-as-library", "-module-name", module,
            "-debug-diagnostic-names",
            "-target", triple, "-I", modules.path, "-I", system.path,
            "-Xcc", "-fmodule-map-file=\(system.appending(path: "module.modulemap").path)",
        ] + sdk + (try sdks.macroPluginArguments())
    }
}

private func captured(_ arguments: [String]) throws -> String {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    process.arguments = arguments
    let output = Pipe()
    let errors = Pipe()
    process.standardOutput = output
    process.standardError = errors
    try process.run()
    let data = output.fileHandleForReading.readDataToEndOfFile()
    let errorData = errors.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else {
        throw Failure(
            "\(arguments.joined(separator: " ")) failed: \(String(decoding: errorData, as: UTF8.self))"
        )
    }
    return String(decoding: data, as: UTF8.self)
}

/// The string `key` names in `text`, which is `swiftc -print-target-info`.
private func jsonString(_ key: String, in text: String) -> String? {
    guard let found = text.range(of: "\"\(key)\"") else {
        return nil
    }
    let rest = text[found.upperBound...]
    guard let opened = rest.firstIndex(of: "\"") else {
        return nil
    }
    var value = ""
    var index = rest.index(after: opened)
    while index < rest.endIndex {
        let character = rest[index]
        if character == "\\" {
            let escaped = rest.index(after: index)
            guard escaped < rest.endIndex else {
                return nil
            }
            value.append(rest[escaped])
            index = rest.index(after: escaped)
            continue
        }
        if character == "\"" {
            return value
        }
        value.append(character)
        index = rest.index(after: index)
    }
    return nil
}

/// A module of the runtime the tool writes the aborting form of.
struct Module {
    let name: String
    /// What it is type-checked for: between them, every clause of each `#if` it holds a `try`
    /// or a `throw` in is compiled.
    let platforms: [Platform]
    /// The conditions of the `#if`s whose clauses those platforms compile between them.
    let checkedConditions: Set<String>

    /// In the order each is built: the Apple runtime stands on the mirror. Where there is no
    /// Apple SDK the mirror is type-checked for the host, which compiles every `#if` of it that
    /// holds a `try` or a `throw`, as none does; the Apple runtime, which calls Apple's
    /// frameworks, is type-checked nowhere else and is kept as it was written.
    #if canImport(Darwin)
        static let mirrorPlatforms: [Platform] = [.macOS, .iOS]
        static let applePlatforms: [Platform] = [.macOS, .iOS]
    #else
        static let mirrorPlatforms: [Platform] = [.linux]
        static let applePlatforms: [Platform] = []
    #endif

    static let all = [
        Module(name: "RydshiftMirror", platforms: mirrorPlatforms, checkedConditions: []),
        Module(
            name: "RydshiftApple", platforms: applePlatforms,
            checkedConditions: [
                "canImport(AppKit) && !targetEnvironment(macCatalyst)", "canImport(UIKit)",
            ]),
    ]
}
