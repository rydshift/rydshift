import Foundation

/// The Swift files under `directory`, relative to it, in order.
func swiftFiles(in directory: URL) throws -> [String] {
    guard let walked = FileManager.default.enumerator(atPath: directory.path) else {
        throw Failure("cannot list \(directory.path)")
    }
    return walked.compactMap { entry in entry as? String }
        .filter { path in path.hasSuffix(".swift") }
        .sorted()
}

/// Writes `text` as `file` under `directory`.
func store(_ text: String, _ directory: URL, _ file: String) throws {
    let path = directory.appending(path: file)
    try FileManager.default.createDirectory(
        at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
    try text.write(to: path, atomically: true, encoding: .utf8)
}

/// Synchronizes `target` with the settled `files` in `work`, stamping each and writing only files
/// whose contents changed so downstream SwiftPM builds stay incremental. Returns the count of
/// files written or removed.
func sync(_ target: URL, with work: URL, files: [String]) throws -> Int {
    try stamp(work, files: files)
    let fileSet = Set(files)
    var updated = 0
    if FileManager.default.fileExists(atPath: target.path) {
        for existing in try swiftFiles(in: target) {
            let existingURL = target.appending(path: existing)
            let text = try String(contentsOf: existingURL, encoding: .utf8)
            guard text.hasPrefix(header) else {
                throw Failure("\(existingURL.path) is no file this tool wrote; nothing replaced")
            }
            if !fileSet.contains(existing) {
                try FileManager.default.removeItem(at: existingURL)
                updated += 1
            }
        }
    } else {
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: true)
    }
    for file in files {
        let desired = try String(contentsOf: work.appending(path: file), encoding: .utf8)
        let destination = target.appending(path: file)
        if FileManager.default.fileExists(atPath: destination.path) {
            do {
                if try String(contentsOf: destination, encoding: .utf8) == desired { continue }
            } catch {
                // A destination that is there but cannot be read is rewritten.
                print("aborting: \(destination.path) could not be read (\(error)); rewriting it")
            }
        }
        try store(desired, target, file)
        updated += 1
    }
    return updated
}

/// Gives each of `files` in `directory` the header, and takes off the spaces a removed effect
/// leaves at the end of a line.
func stamp(_ directory: URL, files: [String]) throws {
    for file in files {
        let text = try String(contentsOf: directory.appending(path: file), encoding: .utf8)
        try store("\(header)`\(file)`.\n" + text, directory, file)
    }
    try trimEnds(directory, files: files)
}

/// Takes off the spaces a removed effect leaves at the end of a line of each of `files`.
func trimEnds(_ directory: URL, files: [String]) throws {
    for file in files {
        let text = try String(contentsOf: directory.appending(path: file), encoding: .utf8)
        let lines = text.split(separator: "\n", omittingEmptySubsequences: false).map { line in
            line.replacing(#/[ \t]+$/#, with: "")
        }
        let trimmed = lines.joined(separator: "\n")
        if trimmed != text {
            try store(trimmed, directory, file)
        }
    }
}

/// Removes `directory`, where each of its files is one this tool wrote, and nothing otherwise.
func clear(_ directory: URL) throws {
    guard FileManager.default.fileExists(atPath: directory.path) else {
        return
    }
    for file in try swiftFiles(in: directory) {
        let text = try String(contentsOf: directory.appending(path: file), encoding: .utf8)
        guard text.hasPrefix(header) else {
            throw Failure("\(directory.path)/\(file) is no file this tool wrote; nothing replaced")
        }
    }
    try FileManager.default.removeItem(at: directory)
}
