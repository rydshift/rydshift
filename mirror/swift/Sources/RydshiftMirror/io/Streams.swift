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

/// One write of `buffer` to `descriptor`, as libc writes it.
private func writeStream(_ descriptor: Int32, _ buffer: UnsafeRawBufferPointer) -> Swift.Int {
    write(descriptor, buffer.baseAddress, buffer.count)
}

/// Rust's `StdoutRaw` and `StderrRaw`: the streams themselves. Each write is one write of the
/// descriptor, which may take fewer bytes than it is handed; a closed descriptor takes every byte,
/// as Rust's `handle_ebadf` has it.
public struct StdoutRaw {}
public struct StderrRaw {}

enum RawStream {
    /// How many buffers one `writev` takes, as Rust's `max_iov` has it.
    static let maxIov = 1024

    static func write(_ descriptor: Int32, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        let written = bytes.withUnsafeBytes { (buffer: UnsafeRawBufferPointer) in writeStream(descriptor, buffer) }
        if written < 0 { return errno == EBADF ? .ok(Swift.UInt(bytes.count)) : .err(IoError(code: errno)) }
        return .ok(Swift.UInt(written))
    }

    /// `writev` of the first `maxIov` buffers.
    static func writeVectored(_ descriptor: Int32, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        write(descriptor, ArraySlice(buffers.prefix(maxIov).joined()))
    }

    /// `write_all`'s default over `write`: an `Interrupted` error tried again, and a write that
    /// takes nothing failing with `WriteZero`.
    static func writeAll(_ descriptor: Int32, _ bytes: ArraySlice<UInt8>) -> RustResult<(), IoError> {
        var rest = bytes
        while !rest.isEmpty {
            switch write(descriptor, rest) {
            case .ok(0): return .err(IoError.writeAllEof)
            case .ok(let count): rest = rest.dropFirst(Swift.Int(count))
            case .err(let error) where IoError.kind(error) == "Interrupted": continue
            case .err(let error): return .err(error)
            }
        }
        return .ok(())
    }
}

public enum StdoutRawWrite: IoWriteWitness {
    public typealias Value = StdoutRaw

    public static func write(_ writer: MutRef<StdoutRaw>, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        RawStream.write(1, bytes)
    }

    public static func writeVectored(_ writer: MutRef<StdoutRaw>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        RawStream.writeVectored(1, buffers)
    }

    public static func isWriteVectored(_ writer: StdoutRaw) -> Swift.Bool { true }

    public static func flush(_ writer: MutRef<StdoutRaw>) -> RustResult<(), IoError> { .ok(()) }

    public static func writeAll(_ writer: MutRef<StdoutRaw>, _ bytes: ArraySlice<UInt8>) -> RustResult<(), IoError> {
        RawStream.writeAll(1, bytes)
    }
}

public enum StderrRawWrite: IoWriteWitness {
    public typealias Value = StderrRaw

    public static func write(_ writer: MutRef<StderrRaw>, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        RawStream.write(2, bytes)
    }

    public static func writeVectored(_ writer: MutRef<StderrRaw>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        RawStream.writeVectored(2, buffers)
    }

    public static func isWriteVectored(_ writer: StderrRaw) -> Swift.Bool { true }

    public static func flush(_ writer: MutRef<StderrRaw>) -> RustResult<(), IoError> { .ok(()) }

    public static func writeAll(_ writer: MutRef<StderrRaw>, _ bytes: ArraySlice<UInt8>) -> RustResult<(), IoError> {
        RawStream.writeAll(2, bytes)
    }
}

/// `io::Write` on a handle of a standard stream or its lock. What stands for the writer is
/// evaluated by the caller and names the stream alone. Standard output writes through its line
/// writer, or the island once the program writes there; standard error writes the raw stream.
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

    /// Standard output's line writer, made at its first write. Only under `stdoutLock`.
    static func stdoutLine() throws(Panic) -> LineWriter<StdoutRaw> {
        if let line { return line }
        let made = try LineWriter.withCapacity(Swift.UInt(capacity), StdoutRaw(), StdoutRawWrite.self)
        line = made
        return made
    }

    /// `write_fmt` to standard output: each piece by `write_all` under its lock, held throughout,
    /// failing where the standard library's own instance does.
    public static func stdoutWriteFmt<Writer>(_ writer: Writer, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            try StdoutWrite<Writer>.writeFmt(
                MutRef.of(writer), arguments, failingAt: StdLocations.current.text.printFormatterError)
        }
    }

    /// `write_fmt` to standard error.
    public static func stderrWriteFmt<Writer>(_ writer: Writer, _ arguments: Arguments) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stderrLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            try StderrWrite<Writer>.writeFmt(
                MutRef.of(writer), arguments, failingAt: StdLocations.current.text.printFormatterError)
        }
    }

    /// `write` to standard output: `LineWriterShim`'s, which counts fewer bytes than it is handed
    /// where what follows the last newline does not fit its buffer.
    public static func stdoutWrite<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<Swift.UInt, IoError> in
            if let island {
                try written(Array(bytes), through: island)
                return .ok(Swift.UInt(bytes.count))
            }
            return try LineWriterWrite<StdoutRaw>.write(MutRef.of(try stdoutLine()), bytes)
        }
    }

    /// `write` to standard error: one write of the raw stream.
    public static func stderrWrite<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>)
        -> RustResult<Swift.UInt, IoError>
    {
        stderrLock.locked { () -> RustResult<Swift.UInt, IoError> in RawStream.write(2, bytes) }
    }

    /// `write_all` to standard output.
    public static func stdoutWriteAll<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            if let island {
                try written(Array(bytes), through: island)
                return .ok(())
            }
            return try LineWriterWrite<StdoutRaw>.writeAll(MutRef.of(try stdoutLine()), bytes)
        }
    }

    /// `write_all` to standard error.
    public static func stderrWriteAll<Writer>(_ writer: Writer, _ bytes: ArraySlice<UInt8>) -> RustResult<(), IoError> {
        stderrLock.locked { () -> RustResult<(), IoError> in RawStream.writeAll(2, bytes) }
    }

    /// `write_vectored` to standard output: `LineWriterShim`'s.
    public static func stdoutWriteVectored<Writer>(_ writer: Writer, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        throws(Panic) -> RustResult<Swift.UInt, IoError>
    {
        try stdoutLock.locked { () throws(Panic) -> RustResult<Swift.UInt, IoError> in
            if let island {
                let bytes = Array(buffers.joined())
                try written(bytes, through: island)
                return .ok(Swift.UInt(bytes.count))
            }
            return try LineWriterWrite<StdoutRaw>.writeVectored(MutRef.of(try stdoutLine()), buffers)
        }
    }

    /// `write_vectored` to standard error: one `writev` of the raw stream.
    public static func stderrWriteVectored<Writer>(_ writer: Writer, _ buffers: ArraySlice<ArraySlice<UInt8>>)
        -> RustResult<Swift.UInt, IoError>
    {
        stderrLock.locked { () -> RustResult<Swift.UInt, IoError> in RawStream.writeVectored(2, buffers) }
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

    /// `flush` of standard output: its line writer's, what it buffers written.
    public static func stdoutFlush<Writer>(_ writer: Writer) throws(Panic) -> RustResult<(), IoError> {
        try stdoutLock.locked { () throws(Panic) -> RustResult<(), IoError> in
            if let island {
                island.flushOut()
                return .ok(())
            }
            return try LineWriterWrite<StdoutRaw>.flush(MutRef.of(try stdoutLine()))
        }
    }

    /// `flush` of standard error, which holds nothing back.
    public static func stderrFlush<Writer>(_ writer: Writer) -> RustResult<(), IoError> {
        .ok(())
    }
}
