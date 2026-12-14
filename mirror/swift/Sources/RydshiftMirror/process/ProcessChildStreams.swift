#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The program's end of a child's pipe: a descriptor, read and written as a file's is.
public protocol ProcessPipe {
    static var name: StaticString { get }
    var fd: Int32 { get }
}

/// `process::ChildStdin`.
public struct ProcessChildStdin: ProcessPipe, Sendable {
    public static let name: StaticString = "ChildStdin"
    public let fd: Int32

    public func drop() throws(Panic) { _ = close(fd) }

    public typealias Debug = ProcessPipeDebug<ProcessChildStdin>

    /// `Write` of a child's standard input and of a shared one.
    public enum IoWrite: IoWriteWitness {
        public typealias Value = ProcessChildStdin

        public static func write(_ writer: MutRef<ProcessChildStdin>, _ bytes: ArraySlice<UInt8>) throws(Panic)
            -> RustResult<Swift.UInt, IoError>
        {
            FsFile(fd: writer.value.fd).write(bytes)
        }

        /// `writev` of the first `max_iov` buffers, one write of what they hold.
        public static func writeVectored(_ writer: MutRef<ProcessChildStdin>, _ buffers: ArraySlice<ArraySlice<UInt8>>)
            throws(Panic) -> RustResult<Swift.UInt, IoError>
        {
            FsFile(fd: writer.value.fd).write(ArraySlice(buffers.prefix(RawStream.maxIov).joined()))
        }

        public static func isWriteVectored(_ writer: ProcessChildStdin) -> Swift.Bool { true }

        public static func flush(_ writer: MutRef<ProcessChildStdin>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }
    }
}

/// `process::ChildStdout`.
public struct ProcessChildStdout: ProcessPipe, Sendable {
    public static let name: StaticString = "ChildStdout"
    public let fd: Int32

    public func drop() throws(Panic) { _ = close(fd) }

    public typealias Debug = ProcessPipeDebug<ProcessChildStdout>
    public typealias IoRead = ProcessPipeRead<ProcessChildStdout>
}

/// `process::ChildStderr`.
public struct ProcessChildStderr: ProcessPipe, Sendable {
    public static let name: StaticString = "ChildStderr"
    public let fd: Int32

    public func drop() throws(Panic) { _ = close(fd) }

    public typealias Debug = ProcessPipeDebug<ProcessChildStderr>
    public typealias IoRead = ProcessPipeRead<ProcessChildStderr>
}

/// `ChildStdin { .. }` and its like, which say nothing of the pipe.
public enum ProcessPipeDebug<Pipe: ProcessPipe>: DebugWitness {
    public static func fmt(_ value: Pipe, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try DebugStruct(formatter, Str(Pipe.name)).finishNonExhaustive()
    }
}

/// `Read` of `ChildStdout` and `ChildStderr`.
public enum ProcessPipeRead<Pipe: ProcessPipe>: IoReadWitness {
    public static func read(_ reader: MutRef<Pipe>, _ buf: MutSlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        FsFile(fd: reader.value.fd).read(buf)
    }

    /// Read into the cursor as it is, which stays as initialized as it was.
    public static func readBuf(_ reader: MutRef<Pipe>, _ buf: MutSlice<UInt8>, _ cursor: ReadCursor) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        FsFile(fd: reader.value.fd).read(buf)
    }

    public static func readVectored(_ reader: MutRef<Pipe>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let file = FsFile(fd: reader.value.fd)
        return try FsFile.IoRead.readVectored(MutRef(get: { file }, set: { _ in }), buffers)
    }

    public static func isReadVectored(_ reader: Pipe) -> Swift.Bool { true }
}
