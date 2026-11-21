#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The process's standard input: one `BufReader` of `DEFAULT_BUF_SIZE` bytes over the raw stream,
/// behind a lock that is not reentrant, as Rust's `Mutex<BufReader<StdinRaw>>` is. A handle locks
/// it for each read; a lock holds it until it is dropped. A closed descriptor reads as nothing, as
/// Rust's `handle_ebadf` reads it.
public struct Stdin {
    public init() {}
}

/// `io::StdinLock`: standard input's lock, held until the lock is dropped.
public final class StdinLock {
    init() {
        Io.stdinLock.lock()
    }

    public func drop() {
        Io.stdinLock.unlock()
    }
}

/// One read of the raw stream into `buffer`, as libc reads it.
private func readStream(_ buffer: UnsafeMutableRawBufferPointer) -> Swift.Int {
    read(0, buffer.baseAddress, buffer.count)
}

/// `StdinRaw`: what reads the stream itself.
public struct StdinRaw {}

public enum StdinRawRead: IoReadWitness {
    public typealias Value = StdinRaw

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Value>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try read(reader, buf)
    }

    public static func read(_ reader: MutRef<StdinRaw>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        var bytes = [UInt8](repeating: 0, count: buf.count)
        let read = bytes.withUnsafeMutableBytes(readStream)
        if read < 0 {
            return errno == EBADF ? .ok(0) : .err(IoError(code: errno))
        }
        for index in 0..<read { buf[index] = bytes[index] }
        return .ok(Swift.UInt(read))
    }
}

extension Io {
    static let stdinLock = Monitor(.plain)
    nonisolated(unsafe) static let stdinBuffer = BufReader<StdinRaw>.withCapacity(
        Swift.UInt(IoReads.defaultBufSize), StdinRaw())

    /// The buffer every handle and lock reads.
    static var stdinPlace: MutRef<BufReader<StdinRaw>> { MutRef.of(stdinBuffer) }

    public static func stdin() -> Stdin { Stdin() }

    public static func lockStdin(_ handle: Stdin) -> StdinLock { StdinLock() }

    /// `Stdin::read_line`: its lock's, held for the read.
    public static func stdinReadLine(_ handle: Stdin, _ buf: RustString) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        try stdinLock.locked { () throws(Panic) in try BufReaderBufRead<StdinRawRead>.readLine(stdinPlace, buf) }
    }

    /// `Stdin::lines`: the lines of its lock, which they hold until they are dropped.
    public static func stdinLines(_ handle: Stdin) -> IoLines<StdinLock> {
        IoLines(StdinLock(), StdinLockBufRead.self).droppingReader { (lock: StdinLock) throws(Panic) in lock.drop() }
    }
}

/// `Read` of a handle of standard input, or a shared one: the buffer's, its lock held for each call.
public enum StdinRead: IoReadWitness {
    public typealias Value = Stdin

    public static func readBuf(_ reader: MutRef<Stdin>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.readBuf(Io.stdinPlace, buf, cursor) }
    }

    static func locked<Given>(_ read: () throws(Panic) -> Given) throws(Panic) -> Given {
        try Io.stdinLock.locked(read)
    }

    public static func read(_ reader: MutRef<Stdin>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.read(Io.stdinPlace, buf) }
    }

    public static func readVectored(_ reader: MutRef<Stdin>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.readVectored(Io.stdinPlace, buffers) }
    }

    public static func isReadVectored(_ reader: Stdin) -> Swift.Bool { StdinRawRead.isReadVectored(StdinRaw()) }

    public static func readExact(_ reader: MutRef<Stdin>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.readExact(Io.stdinPlace, buf) }
    }

    public static func readToEnd(_ reader: MutRef<Stdin>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.readToEnd(Io.stdinPlace, buf) }
    }

    public static func readToString(_ reader: MutRef<Stdin>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try locked { () throws(Panic) in try BufReaderRead<StdinRawRead>.readToString(Io.stdinPlace, buf) }
    }
}

/// `Read` of standard input's lock, which holds it: the buffer's.
public enum StdinLockRead: IoReadWitness {
    public typealias Value = StdinLock

    public static func readBuf(_ reader: MutRef<StdinLock>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderRead<StdinRawRead>.readBuf(Io.stdinPlace, buf, cursor)
    }

    public static func read(_ reader: MutRef<StdinLock>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderRead<StdinRawRead>.read(Io.stdinPlace, buf)
    }

    public static func readVectored(_ reader: MutRef<StdinLock>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderRead<StdinRawRead>.readVectored(Io.stdinPlace, buffers)
    }

    public static func isReadVectored(_ reader: StdinLock) -> Swift.Bool { StdinRawRead.isReadVectored(StdinRaw()) }

    public static func readExact(_ reader: MutRef<StdinLock>, _ buf: MutSlice<UInt8>) throws(Panic)
        -> RustResult<(), IoError>
    {
        try BufReaderRead<StdinRawRead>.readExact(Io.stdinPlace, buf)
    }

    public static func readToEnd(_ reader: MutRef<StdinLock>, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderRead<StdinRawRead>.readToEnd(Io.stdinPlace, buf)
    }

    public static func readToString(_ reader: MutRef<StdinLock>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderRead<StdinRawRead>.readToString(Io.stdinPlace, buf)
    }
}

/// `BufRead` of standard input's lock: the buffer's.
public enum StdinLockBufRead: IoBufReadWitness {
    public typealias Value = StdinLock
    public typealias Bound0 = StdinLockRead

    public static func fillBuf(_ reader: MutRef<StdinLock>) throws(Panic) -> RustResult<ArraySlice<UInt8>, IoError> {
        try BufReaderBufRead<StdinRawRead>.fillBuf(Io.stdinPlace)
    }

    public static func consume(_ reader: MutRef<StdinLock>, _ amount: Swift.UInt) throws(Panic) {
        try BufReaderBufRead<StdinRawRead>.consume(Io.stdinPlace, amount)
    }

    public static func readUntil(_ reader: MutRef<StdinLock>, _ byte: UInt8, _ buf: Vec<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderBufRead<StdinRawRead>.readUntil(Io.stdinPlace, byte, buf)
    }

    public static func readLine(_ reader: MutRef<StdinLock>, _ buf: RustString) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try BufReaderBufRead<StdinRawRead>.readLine(Io.stdinPlace, buf)
    }
}

extension Stdin {
    /// `Debug`: its name, and nothing of what it shares.
    public enum Debug: DebugWitness {
        public typealias Value = Stdin

        public static func fmt(_ value: Stdin, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Stdin")).finishNonExhaustive()
        }
    }
}

extension StdinLock {
    /// `Debug`: its name, and nothing of what it holds.
    public enum Debug: DebugWitness {
        public typealias Value = StdinLock

        public static func fmt(_ value: StdinLock, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("StdinLock")).finishNonExhaustive()
        }
    }
}
