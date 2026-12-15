#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `io::PipeReader` and `io::PipeWriter`: the ends of a pipe the program made, each a descriptor
/// read and written as a file's is.
public struct ProcessPipeReader: DescriptorHolder, ProcessPipe, Sendable {
    public static let name: StaticString = "PipeReader"
    public let fd: Int32

    public init(fd: Int32) { self.fd = fd }

    public func drop() throws(Panic) { _ = close(fd) }

    public typealias Debug = DescriptorDebug<ProcessPipeReader>
    public typealias IoRead = ProcessPipeRead<ProcessPipeReader>
}

public struct ProcessPipeWriter: DescriptorHolder, ProcessPipe, Sendable {
    public static let name: StaticString = "PipeWriter"
    public let fd: Int32

    public init(fd: Int32) { self.fd = fd }

    public func drop() throws(Panic) { _ = close(fd) }

    public typealias Debug = DescriptorDebug<ProcessPipeWriter>
    public typealias IoWrite = ProcessPipeWrite<ProcessPipeWriter>
}

/// `os::fd::OwnedFd`: a descriptor, closed as it drops.
public struct ProcessOwnedFd: DescriptorHolder, Sendable {
    public let fd: Int32

    public init(fd: Int32) { self.fd = fd }

    public func drop() throws(Panic) { _ = close(fd) }

    public enum Debug: DebugWitness {
        public static func fmt(_ value: ProcessOwnedFd, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugNumbered("OwnedFd", value.fd, formatter)
        }
    }
}

/// `os::fd::BorrowedFd`: a descriptor another owns, which a copy lends again.
public struct ProcessBorrowedFd: DescriptorHolder, Sendable {
    public let fd: Int32

    public init(fd: Int32) { self.fd = fd }

    public enum Debug: DebugWitness {
        public static func fmt(_ value: ProcessBorrowedFd, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try debugNumbered("BorrowedFd", value.fd, formatter)
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: ProcessBorrowedFd, at location: Location) throws(Panic) -> ProcessBorrowedFd { value }
    }

    public enum Copy: CopyWitness {
        public static func copy(_ value: ProcessBorrowedFd) -> ProcessBorrowedFd { value }
    }
}

/// `OwnedFd { fd: 3 }` and `BorrowedFd { fd: 3 }`.
func debugNumbered(_ name: StaticString, _ fd: Int32, _ formatter: Formatter) throws(Panic) -> FmtResult {
    try Formatter.debugStruct(
        formatter, Str(name),
        [(Str("fd"), DynDebug { (inner: Formatter) throws(Panic) in try Integer<Int32>.Debug.fmt(fd, inner) })])
}

/// The derived `Debug` of a pipe's end: `PipeReader(FileDesc(OwnedFd { fd: 3 }))`.
public enum DescriptorDebug<Pipe: ProcessPipe & DescriptorHolder>: DebugWitness {
    public static func fmt(_ value: Pipe, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let owned = DynDebug { (inner: Formatter) throws(Panic) in try debugNumbered("OwnedFd", value.fd, inner) }
        let file = DynDebug { (inner: Formatter) throws(Panic) in try Formatter.debugTuple(inner, Str("FileDesc"), [owned]) }
        return try Formatter.debugTuple(formatter, Str(Pipe.name), [file])
    }
}

/// `Write` of a pipe's end the program writes, and of a shared one.
public enum ProcessPipeWrite<Pipe: ProcessPipe>: IoWriteWitness {
    public static func write(_ writer: MutRef<Pipe>, _ bytes: ArraySlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError> {
        FsFile(fd: writer.value.fd).write(bytes)
    }

    /// `writev` of the first `max_iov` buffers, one write of what they hold.
    public static func writeVectored(_ writer: MutRef<Pipe>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        FsFile(fd: writer.value.fd).write(ArraySlice(buffers.prefix(RawStream.maxIov).joined()))
    }

    public static func isWriteVectored(_ writer: Pipe) -> Swift.Bool { true }

    public static func flush(_ writer: MutRef<Pipe>) throws(Panic) -> RustResult<(), IoError> { .ok(()) }
}

extension Process {
    /// `io::pipe`: both ends closed as a child is started, as `anon_pipe` makes them.
    public static func pipe() -> RustResult<(ProcessPipeReader, ProcessPipeWriter), IoError> {
        switch Spawning.anonPipe() {
        case .ok(let ends): return .ok((ProcessPipeReader(fd: ends.read), ProcessPipeWriter(fd: ends.write)))
        case .err(let error): return .err(error)
        }
    }

    /// `try_clone` of a pipe's end and of an `OwnedFd`, and a `BorrowedFd`'s
    /// `try_clone_to_owned`: a second descriptor at 3 or past it.
    public static func descriptorTryClone<Held: DescriptorHolder, Made: DescriptorHolder>(
        _ held: Held, _ made: Made.Type
    ) -> RustResult<Made, IoError> {
        switch FsCalls.checked(fcntl(held.fd, F_DUPFD_CLOEXEC, 3)) {
        case .ok(let duplicate): return .ok(Made(fd: duplicate))
        case .err(let error): return .err(error)
        }
    }

    public static func descriptorTryClone<Held: DescriptorHolder>(_ held: Held) -> RustResult<Held, IoError> {
        descriptorTryClone(held, Held.self)
    }

    public static func descriptorTryClone(_ held: ProcessBorrowedFd) -> RustResult<ProcessOwnedFd, IoError> {
        descriptorTryClone(held, ProcessOwnedFd.self)
    }

    /// `BorrowedFd::borrow_raw`, which tracks its caller.
    public static func descriptorBorrowRaw(_ fd: Int32, at location: Location) throws(Panic) -> ProcessBorrowedFd {
        ProcessBorrowedFd(fd: try Descriptors.checked(fd, at: location))
    }

    /// `os::unix::fs::fchown` of the descriptor it was lent.
    public static func fchown(_ held: ProcessBorrowedFd, _ uid: UInt32?, _ gid: UInt32?) -> RustResult<(), IoError> {
        FsCalls.unit(FsCalls.checked(Glue.fchown(held.fd, uid ?? UInt32.max, gid ?? UInt32.max)))
    }

    private enum Glue {
        static func fchown(_ fd: Int32, _ uid: UInt32, _ gid: UInt32) -> Int32 {
            #if canImport(Darwin)
                Darwin.fchown(fd, uid_t(uid), gid_t(gid))
            #else
                Glibc.fchown(fd, uid_t(uid), gid_t(gid))
            #endif
        }
    }
}
