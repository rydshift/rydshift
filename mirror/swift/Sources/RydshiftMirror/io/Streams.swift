#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `io::Stdout`: a handle of standard output, which holds nothing of its own.
public struct Stdout {
    public init() {}
}

/// `io::Stderr`: a handle of standard error, which holds nothing of its own.
public struct Stderr {
    public init() {}
}

/// `io::StdoutLock`: standard output's reentrant lock, held until the lock is dropped, so what
/// another thread prints waits for it as Rust's does.
public final class StdoutLock {
    init() {
        Io.stdoutLock.lock()
    }

    public func drop() {
        Io.stdoutLock.unlock()
    }
}

/// `io::StderrLock`: standard error's reentrant lock, held until the lock is dropped.
public final class StderrLock {
    init() {
        Io.stderrLock.lock()
    }

    public func drop() {
        Io.stderrLock.unlock()
    }
}

/// `io::Write` on a handle of a standard stream or its lock. What stands for the writer is
/// evaluated by the caller and names the stream alone.
extension Io {
    /// `io::stdout`.
    public static func stdout() -> Stdout {
        Stdout()
    }

    /// `io::stderr`.
    public static func stderr() -> Stderr {
        Stderr()
    }

    /// `Stdout::lock`.
    public static func lockStdout<Writer>(_ writer: Writer) -> StdoutLock {
        StdoutLock()
    }

    /// `Stderr::lock`.
    public static func lockStderr<Writer>(_ writer: Writer) -> StderrLock {
        StderrLock()
    }

    /// `write_fmt` to standard output: what `print!` writes, and the stream's refusal given back
    /// rather than raised.
    public static func stdoutWriteFmt<Writer>(_ writer: Writer, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            let (bytes, failed) = try arguments.written()
            if let refused = try stdoutWritten(bytes) { return .err(refused) }
            if failed {
                try Panics.raise(bytes: Array(streamDidNot.utf8), .literal, at: StdLocations.current.text.printFormatterError)
            }
            return .ok(())
        }
    }

    /// `write_fmt` to standard error.
    public static func stderrWriteFmt<Writer>(_ writer: Writer, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stderrLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            let (bytes, failed) = try arguments.written()
            if !writeAll(2, bytes) { return .err(IoError(code: errno)) }
            if failed {
                try Panics.raise(bytes: Array(streamDidNot.utf8), .literal, at: StdLocations.current.text.printFormatterError)
            }
            return .ok(())
        }
    }

    /// `write` to standard output: every byte taken, and their count.
    public static func stdoutWrite<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        switch try stdoutWriteAll(writer, bytes) {
        case .ok: return .ok(Swift.UInt(bytes.count))
        case .err(let error): return .err(error)
        }
    }

    /// `write` to standard error: every byte taken, and their count.
    public static func stderrWrite<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>)
        -> RustResult<Swift.UInt, IoError>
    {
        switch stderrWriteAll(writer, bytes) {
        case .ok: return .ok(Swift.UInt(bytes.count))
        case .err(let error): return .err(error)
        }
    }

    /// `write_all` to standard output: every byte, behind what of a line waits.
    public static func stdoutWriteAll<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            if let refused = try stdoutWritten(Array(bytes)) { return .err(refused) }
            return .ok(())
        }
    }

    /// `write_all` to standard error.
    public static func stderrWriteAll<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) -> RustResult<(), IoError> {
        stderrLock.locked { () -> RustResult<(), IoError> in
            writeAll(2, Array(bytes)) ? .ok(()) : .err(IoError(code: errno))
        }
    }

    /// `io::Write`'s vectored writes on standard output or standard error, whose raw handle takes
    /// every buffer at once.
    public static func stdoutWriteVectored<Writer>(_ writer: Writer, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try StdoutWrite<Writer>.writeVectored(MutRef.of(writer), buffers)
    }

    public static func stderrWriteVectored<Writer>(_ writer: Writer, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        StderrWrite<Writer>.writeVectored(MutRef.of(writer), buffers)
    }

    public static func streamIsWriteVectored<Writer>(_ writer: Writer) -> Swift.Bool { true }

    public static func stdoutWriteAllVectored<Writer>(_ writer: Writer, _ buffers: MutSlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try StdoutWrite<Writer>.writeAllVectored(MutRef.of(writer), buffers)
    }

    public static func stderrWriteAllVectored<Writer>(_ writer: Writer, _ buffers: MutSlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<(), IoError>
    {
        try StderrWrite<Writer>.writeAllVectored(MutRef.of(writer), buffers)
    }

    /// `flush` of standard output: what of a line waits is written.
    public static func stdoutFlush<Writer>(_ writer: Writer) -> RustResult<(), IoError> {
        stdoutLock.locked { () -> RustResult<(), IoError> in
            if let island {
                island.flushOut()
                return .ok(())
            }
            let rest = waiting
            waiting = []
            return writeAll(1, rest) ? .ok(()) : .err(IoError(code: errno))
        }
    }

    /// `flush` of standard error, which holds nothing back.
    public static func stderrFlush<Writer>(_ writer: Writer) -> RustResult<(), IoError> {
        .ok(())
    }

    /// Writes `bytes` to standard output under its lock, through the island once the program
    /// writes there: the stream's refusal, if it refused them.
    static func stdoutWritten(_ bytes: [UInt8]) throws(Panic) -> IoError? {
        if let island {
            try written(bytes, through: island)
            return nil
        }
        return writeStdout(bytes) ? nil : IoError(code: errno)
    }
}
