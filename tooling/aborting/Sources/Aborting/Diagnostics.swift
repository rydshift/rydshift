import Foundation

/// What the compiler said at a place in a file, by the name `-debug-diagnostic-names` gives it.
struct Diagnostic: Hashable {
    let file: String
    let line: Int
    let column: Int
    let severity: String
    let message: String
    let name: String
    /// Whether the compiler said it of what a macro there expands to.
    let expanded: Bool

    var described: String {
        "\(file):\(line):\(column): \(severity): \(message) [\(name)]"
    }
}

/// What settling makes of what the compiler says after the effects are taken out.
enum Settling {
    /// `try` that covers no call that throws any more: it is removed.
    case untried
    /// `catch` of a `do` whose body throws nothing any more: the `do` keeps its body alone.
    case uncaught
    /// `throw` in a function that throws nothing any more, which a panic cannot reach under
    /// abort: it ends the process, as reaching it would be an invariant broken.
    case unthrown
    /// `try` of what still throws, in a function that throws nothing. A poll never cancels what
    /// it polls, so a throw there ends the process, naming what was thrown.
    case forced
    /// A closure Swift takes to throw for the `try` it holds, where what it is handed to throws
    /// nothing any more: its own `try`s are removed. One that still covers what throws is then
    /// a throwing call without `try`, which nothing settles.
    case closureUntried
    /// `try` that covers nothing in what a macro expands an argument of it to: its own
    /// arguments' `try`s are removed, as a closure's are. Which of them covered nothing the
    /// expansion does not say, so one that covered what throws is put back as `macroRetried`.
    case macroUntried
    /// A call that throws without `try` in what a macro expands an argument of it to, after its
    /// `try`s were removed: its first argument is tried whole.
    case macroRetried
    /// Both of those at once: the argument tried whole still covers what throws, so the `try`
    /// that covers nothing is one of a closure in it, whose own `try`s are removed.
    case macroClosuresUntried
    /// `_ = ` of what gives `()` now that it throws nothing: the call alone.
    case undiscarded
    /// A binding only what settling removed read: it binds nothing.
    case unread

    init?(_ diagnostic: Diagnostic) {
        switch diagnostic.name {
        case "no_throw_in_try" where diagnostic.expanded: self = .macroUntried
        case "no_throw_in_try": self = .untried
        case "throwing_call_without_try" where diagnostic.expanded: self = .macroRetried
        case "unreachable_catch", "no_throw_in_do_with_catch": self = .uncaught
        case "throw_in_nonthrowing_function": self = .unthrown
        case "cannot_convert_thrown_type" where diagnostic.message.hasSuffix("error type 'Never'"):
            self = .unthrown
        case "discard_expr_void_result_redundant": self = .undiscarded
        case "variable_never_used": self = .unread
        case "try_unhandled", "throwing_call_unhandled": self = .forced
        case "throws_functiontype_mismatch": self = .closureUntried
        // A closure that throws for its `try` alone, returned or handed on as what throws nothing.
        case "cannot_convert_to_return_type" where diagnostic.message.contains(") throws -> "):
            self = .closureUntried
        case "cannot_convert_argument_value" where diagnostic.message.contains(") throws -> "):
            self = .closureUntried
        default: return nil
        }
    }
}

/// The diagnostics of a type-check run as `arguments`, in order.
func typeChecked(_ arguments: [String]) throws -> [Diagnostic] {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    process.arguments = ["swiftc"] + arguments
    let output = Pipe()
    process.standardOutput = output
    process.standardError = output
    try process.run()
    let data = output.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    let text = plain(String(decoding: data, as: UTF8.self))
    let diagnostics = parsed(lines: text)
    if process.terminationStatus != 0 && !diagnostics.contains(where: { value in value.severity == "error" }) {
        throw Failure("swiftc failed without a diagnostic of a file:\n\(text)")
    }
    return diagnostics
}

/// `text` without the colours and the links a terminal shows.
private func plain(_ text: String) -> String {
    text.replacing(#/\u{1B}\[[0-9;]*m/#, with: "")
        .replacing(#/\u{1B}\]8;;[^\u{1B}]*\u{1B}\\/#, with: "")
}

/// The diagnostics `text` reports: each at a place in a file, and each said of what a macro
/// expands to, at the place its note says the expansion comes from.
private func parsed(lines text: String) -> [Diagnostic] {
    let lines = text.split(separator: "\n").map(String.init)
    var found: [Diagnostic] = []
    for (index, line) in lines.enumerated() {
        if let diagnostic = parsed(line) {
            found.append(diagnostic)
            continue
        }
        let expansion = #/^macro expansion #\w+:\d+:\d+: (error|warning): (.*?) \[([a-z_]+)\]/#
        let origin = #/(/.+\.swift):(\d+):(\d+): note: expanded code originates here/#
        guard let said = line.firstMatch(of: expansion) else {
            continue
        }
        let place = lines.dropFirst(index + 1).lazy.compactMap { next in next.firstMatch(of: origin) }
            .first
        guard let place, let number = Int(place.2), let column = Int(place.3) else {
            continue
        }
        found.append(
            Diagnostic(
                file: String(place.1), line: number, column: column, severity: String(said.1),
                message: String(said.2), name: String(said.3), expanded: true))
    }
    return found
}

/// The diagnostic `line` reports, where it is one at a place in a file and no note.
private func parsed(_ line: String) -> Diagnostic? {
    // The name, then what follows it: the group a diagnostic is of, where it is of one.
    let pattern = #/^(.+\.swift):(\d+):(\d+): (error|warning): (.*?) \[([a-z_]+)\]( .*)?$/#
    guard let match = line.wholeMatch(of: pattern),
        let number = Int(match.2), let column = Int(match.3)
    else {
        return nil
    }
    return Diagnostic(
        file: String(match.1), line: number, column: column, severity: String(match.4),
        message: String(match.5), name: String(match.6), expanded: false)
}

/// A failure the tool reports and exits with.
struct Failure: Error, CustomStringConvertible {
    let description: String

    init(_ description: String) {
        self.description = description
    }
}

/// The diagnostics of a build of `package` with its tests, in `scratch`.
func built(_ package: URL, scratch: URL) throws -> Set<Diagnostic> {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    process.arguments = [
        "swift", "build", "--disable-sandbox", "--build-tests", "--package-path", package.path,
        "--scratch-path", scratch.path,
        "-Xswiftc", "-Xfrontend", "-Xswiftc", "-debug-diagnostic-names",
    ]
    let output = Pipe()
    process.standardOutput = output
    process.standardError = output
    try process.run()
    let data = output.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    let text = plain(String(decoding: data, as: UTF8.self))
    let diagnostics = Set(parsed(lines: text))
    if process.terminationStatus != 0 && !diagnostics.contains(where: { value in value.severity == "error" }) {
        throw Failure("the build failed without a diagnostic of a file:\n\(text)")
    }
    return diagnostics
}
