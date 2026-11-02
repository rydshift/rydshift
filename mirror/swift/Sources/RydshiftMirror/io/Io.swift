#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The process's standard streams, as Rust's `std::io` writes them: standard output through a
/// line buffer, standard error as it is written, each behind a reentrant lock a `print!` holds
/// while it writes, so what two threads print is never mixed.
public enum Io {
    /// Rust's `Stdout`: a reentrant lock around its line buffer and where it writes.
    static let stdoutLock = Monitor(.reentrant)
    /// Rust's `Stderr`: a reentrant lock around the stream.
    static let stderrLock = Monitor(.reentrant)
    /// What of a line waits on standard output, as Rust's `LineWriter` holds it. Read and written
    /// only under `stdoutLock`.
    nonisolated(unsafe) static var waiting: [UInt8] = []
    /// How much Rust's line writer holds before it writes what it holds.
    static let capacity = 1024
    /// The island the program writes its standard output through once it calls into one: the
    /// two are one Rust program, with one line buffer, the island's. Read and written only under
    /// `stdoutLock`.
    nonisolated(unsafe) static var island: IslandEntries?

    /// Writes the program's standard output through `entries`' island from now on, handing it
    /// what of a line waits here.
    static func route(_ entries: IslandEntries) throws(Panic) {
        try stdoutLock.locked { () throws(Panic) in
            if island != nil { return }
            island = entries
            let rest = waiting
            waiting = []
            if !rest.isEmpty { try written(rest, through: entries) }
        }
    }

    /// Writes `bytes` to the island's standard output, behind what of a line waits there.
    static func written(_ bytes: [UInt8], through entries: IslandEntries) throws(Panic) {
        try Island.hand(entries, IslandWriter(bytes: bytes))
        entries.writeOut()
        try Island.ended(entries, try Island.outcome(entries))
    }

    /// Writes all of `bytes` to the file `descriptor`; false when the stream refused them.
    static func writeAll(_ descriptor: Int32, _ bytes: [UInt8]) -> Bool {
        var offset = 0
        while offset < bytes.count {
            let written = bytes[offset...].withUnsafeBytes { buffer in
                write(descriptor, buffer.baseAddress, buffer.count)
            }
            if written < 0 {
                if errno == EINTR { continue }
                return false
            }
            offset += written
        }
        return true
    }

    /// Writes `bytes` to standard output, behind whatever of a line already waits there.
    static func writeStdout(_ bytes: [UInt8]) -> Bool {
        guard let newline = bytes.lastIndex(of: 0x0A) else {
            waiting.append(contentsOf: bytes)
            if waiting.count < capacity { return true }
            let full = waiting
            waiting = []
            return writeAll(1, full)
        }
        let lines = waiting + bytes[...newline]
        waiting = Array(bytes[(newline + 1)...])
        return writeAll(1, lines)
    }

    /// Writes `bytes` to standard error, unbuffered like Rust's, for a report the program cannot
    /// act on failing: Rust's panic hook ignores a stream that refuses its report.
    public static func writeStderr(_ bytes: [UInt8]) {
        _ = writeAll(2, bytes)
    }

    /// Writes whatever of a line waits on standard output, as the process ends: Rust's cleanup
    /// ignores a stream that refuses it then, and leaves the line where another thread holds the
    /// lock, as it takes it only where it is free.
    public static func flushStdout() {
        guard stdoutLock.tryLock() else { return }
        defer { stdoutLock.unlock() }
        if let island {
            island.flushOut()
            return
        }
        let rest = waiting
        waiting = []
        _ = writeAll(1, rest)
    }

    /// `print!`: the text `arguments` write, on standard output.
    public static func print(_ arguments: Arguments) throws(Panic) {
        try stdoutLock.locked { () throws(Panic) in
            let (bytes, failed) = try arguments.written()
            if let island {
                try written(bytes, through: island)
            } else if !writeStdout(bytes) {
                try Panics.raise(
                    "failed printing to stdout: \(Errno.description(errno))", at: StdLocations.current.text.printStdout)
            }
            if failed {
                try Panics.raise(bytes: Array(streamDidNot.utf8), .literal, at: StdLocations.current.text.printFormatterError)
            }
        }
    }

    /// `eprint!`: the text `arguments` write, on standard error.
    public static func eprint(_ arguments: Arguments) throws(Panic) {
        try stderrLock.locked { () throws(Panic) in
            let (bytes, failed) = try arguments.written()
            if !writeAll(2, bytes) {
                try Panics.raise(
                    "failed printing to stderr: \(Errno.description(errno))", at: StdLocations.current.text.printStderr)
            }
            if failed {
                try Panics.raise(bytes: Array(streamDidNot.utf8), .literal, at: StdLocations.current.text.printFormatterError)
            }
        }
    }

    /// `std::process::exit`: writes what waits on standard output and ends the process.
    public static func exit(_ status: Int32) -> Never {
        flushStdout()
        #if canImport(Darwin)
            Darwin.exit(status)
        #else
            Glibc.exit(status)
        #endif
    }

    /// Ends the process at once by `SIGABRT`, as Rust aborts: whatever of a line waits on
    /// standard output is lost with the process, as Rust's line buffer is.
    public static func abort() -> Never {
        #if canImport(Darwin)
            Darwin.abort()
        #else
            Glibc.abort()
        #endif
    }
}

/// How Rust's `io::Error` writes an operating system's error.
enum Errno {
    static func description(_ code: Int32) -> Swift.String {
        guard let text = strerror(code) else { return "os error \(code)" }
        return "\(Swift.String(cString: text)) (os error \(code))"
    }
}
