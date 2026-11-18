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
    /// Standard output's `LineWriter` over the raw stream, as Rust's holds what of a line waits,
    /// made at its first write. Read and written only under `stdoutLock`.
    nonisolated(unsafe) static var line: LineWriter<StdoutRaw>?
    /// How much Rust's standard output buffers.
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
            guard let line, !line.inner.buf.elements.isEmpty else { return }
            let rest = line.inner.buf.elements
            line.inner.buf.elements = []
            try written(rest, through: entries)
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

    /// Writes `bytes` to standard error, unbuffered like Rust's, for a report the program cannot
    /// act on failing: Rust's panic hook ignores a stream that refuses its report.
    public static func writeStderr(_ bytes: [UInt8]) {
        _ = writeAll(2, bytes)
    }

    /// Writes what standard output's line writer buffers, as the process ends: Rust's cleanup
    /// ignores a stream that refuses it then, writes nothing where a write of it panicked, and
    /// leaves the line where another thread holds the lock, as it takes it only where it is free.
    public static func flushStdout() {
        guard stdoutLock.tryLock() else { return }
        defer { stdoutLock.unlock() }
        if let island {
            island.flushOut()
            return
        }
        guard let line, !line.inner.panicked else { return }
        let rest = line.inner.buf.elements
        line.inner.buf.elements = []
        _ = writeAll(1, rest)
    }

    /// `print!`: `write_fmt` to standard output, a failure of the stream raised.
    public static func print(_ arguments: Arguments) throws(Panic) {
        if case .err(let error) = try stdoutWriteFmt(Stdout(), arguments) {
            try failedPrinting("stdout", error, at: StdLocations.current.text.printStdout)
        }
    }

    /// `eprint!`: `write_fmt` to standard error, a failure of the stream raised.
    public static func eprint(_ arguments: Arguments) throws(Panic) {
        if case .err(let error) = try stderrWriteFmt(Stderr(), arguments) {
            try failedPrinting("stderr", error, at: StdLocations.current.text.printStderr)
        }
    }

    /// `print_to`'s panic: `failed printing to {label}: {error}`.
    static func failedPrinting(_ label: Swift.String, _ error: IoError, at location: Location) throws(Panic) -> Never {
        let shown = try RustString.displayed(error, IoError.Display.self)
        try Panics.raise(bytes: Array("failed printing to \(label): ".utf8) + Array(shown.bytes), .formatted, at: location)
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
    /// standard output is lost with the process, as Rust's line buffer is. The signal takes its
    /// default action, which Swift's backtracer, where it catches it, would report.
    public static func abort() -> Never {
        #if canImport(Darwin)
            _ = Darwin.signal(SIGABRT, SIG_DFL)
            Darwin.abort()
        #else
            _ = Glibc.signal(SIGABRT, SIG_DFL)
            Glibc.abort()
        #endif
    }
}
