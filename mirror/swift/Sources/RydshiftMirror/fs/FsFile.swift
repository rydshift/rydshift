#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
    import RydshiftSystem
#endif

/// `fs::File`: an open descriptor, closed as it drops.
public struct FsFile {
    public let fd: Int32

    public init(fd: Int32) { self.fd = fd }

    /// The drop of a file: its descriptor closed, what `close` reports ignored, as Rust's
    /// `OwnedFd` ignores it.
    public func drop() throws(Panic) { closed() }

    func closed() { _ = close(fd) }
}

/// `fs::OpenOptions`, as `OpenOptions::new` makes it.
public struct FsOpenOptions {
    var read = false
    var write = false
    var append = false
    var truncate = false
    var create = false
    var createNew = false
    var customFlags: Int32 = 0
    var mode: UInt32 = 0o666
}

extension IoError {
    /// `io::Error::new(kind, text)`: a custom error of the text, as `From<&str>` boxes it.
    static func custom(_ kind: Swift.String, _ text: Swift.String) -> IoError {
        let bytes = Swift.Array(text.utf8)
        return IoError(repr: .custom(kind: kind, error: Box(DynError.text(RustString(bytes: bytes, cap: Swift.UInt(bytes.count))))))
    }
}

extension TryFromIntError {
    /// The error boxed as a `dyn Error`, as `io::Error::new` boxes it.
    var dynError: DynError {
        let held = self
        return DynError.sourceless(
            { (formatter: Formatter) throws(Panic) -> FmtResult in try TryFromIntError.Display.fmt(held, formatter) },
            { (formatter: Formatter) throws(Panic) -> FmtResult in try TryFromIntError.Debug.fmt(held, formatter) },
            RustLayout(size: 0, align: 1), .unknown("the `TryFromIntError` the file system boxes"))
    }
}

/// What the system's calls on a descriptor answer, as Rust's `cvt` and `cvt_r` read them.
enum FsCalls {
    #if canImport(Darwin)
        /// `READ_LIMIT`: the most one `read` or `write` asks of Darwin.
        static let readLimit = Swift.Int(Int32.max) - 1
    #else
        static let readLimit = Swift.Int.max
    #endif

    /// `cvt`: a negative answer the error `errno` names.
    static func checked(_ result: Int32) -> RustResult<Int32, IoError> {
        result == -1 ? .err(IoError(code: errno)) : .ok(result)
    }

    /// `cvt_r`: `call` again while it is interrupted.
    static func retried(_ call: () -> Int32) -> RustResult<Int32, IoError> {
        while true {
            let result = call()
            if result != -1 { return .ok(result) }
            if errno != EINTR { return .err(IoError(code: errno)) }
        }
    }

    /// `()` of a call's answer, or its error.
    static func unit(_ result: RustResult<Int32, IoError>) -> RustResult<(), IoError> {
        switch result {
        case .ok: return .ok(())
        case .err(let error): return .err(error)
        }
    }
}

extension FsOpenOptions {
    static let needsWrite = "creating or truncating a file requires write or append access"

    /// `get_access_mode`.
    func accessMode() -> RustResult<Int32, IoError> {
        switch (read, write, append) {
        case (true, false, false): return .ok(O_RDONLY)
        case (false, true, false): return .ok(O_WRONLY)
        case (true, true, false): return .ok(O_RDWR)
        case (false, _, true): return .ok(O_WRONLY | O_APPEND)
        case (true, _, true): return .ok(O_RDWR | O_APPEND)
        case (false, false, false):
            let text = create || createNew || truncate ? Self.needsWrite : "must specify at least one of read, write, or append access"
            return .err(IoError.custom("InvalidInput", text))
        }
    }

    /// `get_creation_mode`.
    func creationMode() -> RustResult<Int32, IoError> {
        switch (write, append) {
        case (true, false): break
        case (false, false):
            if truncate || create || createNew { return .err(IoError.custom("InvalidInput", Self.needsWrite)) }
        case (_, true):
            if truncate && !createNew { return .err(IoError.custom("InvalidInput", "append and truncate cannot both be enabled")) }
        }
        switch (create, truncate, createNew) {
        case (false, false, false): return .ok(0)
        case (true, false, false): return .ok(O_CREAT)
        case (false, true, false): return .ok(O_TRUNC)
        case (true, true, false): return .ok(O_CREAT | O_TRUNC)
        case (_, _, true): return .ok(O_CREAT | O_EXCL)
        }
    }

    /// `File::open_c`: the flags built as Rust builds them, then `open`, tried again while
    /// interrupted.
    func open(_ path: [UInt8]) -> RustResult<FsFile, IoError> {
        if path.contains(0) { return .err(Env.interiorNul()) }
        let access: Int32
        switch accessMode() {
        case .ok(let flags): access = flags
        case .err(let error): return .err(error)
        }
        let creation: Int32
        switch creationMode() {
        case .ok(let flags): creation = flags
        case .err(let error): return .err(error)
        }
        let flags = O_CLOEXEC | access | creation | (customFlags & ~O_ACCMODE)
        let opened = Env.withCString(path) { (name: UnsafePointer<CChar>) -> RustResult<Int32, IoError> in
            FsCalls.retried { openPath(name, flags, mode) }
        }
        switch opened {
        case .ok(let fd): return .ok(FsFile(fd: fd))
        case .err(let error): return .err(error)
        }
    }
}

/// `open` with the mode the C library takes, promoted as a variadic argument is.
private func openPath(_ path: UnsafePointer<CChar>, _ flags: Int32, _ mode: UInt32) -> Int32 {
    #if canImport(Darwin)
        Darwin.open(path, flags, mode_t(truncatingIfNeeded: mode))
    #else
        Glibc.open(path, flags, mode_t(mode))
    #endif
}

extension FsFile {
    static func opened(_ path: Vec<UInt8>, _ set: (inout FsOpenOptions) -> Void) -> RustResult<FsFile, IoError> {
        var options = FsOpenOptions()
        set(&options)
        return options.open(path.elements)
    }

    var metadata: RustResult<FsMetadata, IoError> { FsMetadata.of(.descriptor(fd)) }

    /// `read`, of at most `READ_LIMIT` bytes.
    func read(_ buf: MutSlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        var bytes = [UInt8](repeating: 0, count: Swift.min(buf.count, FsCalls.readLimit))
        let count = bytes.withUnsafeMutableBytes { (buffer: UnsafeMutableRawBufferPointer) in
            readDescriptor(fd, buffer)
        }
        if count < 0 { return .err(IoError(code: errno)) }
        for index in 0..<count { buf[index] = bytes[index] }
        return .ok(Swift.UInt(count))
    }

    /// `write`, of at most `READ_LIMIT` bytes.
    func write(_ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        let written = bytes.prefix(FsCalls.readLimit).withUnsafeBytes { (buffer: UnsafeRawBufferPointer) in
            writeDescriptor(fd, buffer)
        }
        if written < 0 { return .err(IoError(code: errno)) }
        return .ok(Swift.UInt(written))
    }

    /// `lseek`: a start past `i64::MAX` wraps negative and is refused, as Rust's cast is.
    func seek(_ from: SeekFrom) -> RustResult<Swift.UInt64, IoError> {
        let (whence, offset): (Int32, Int64) =
            switch from {
            case .Start(let start): (SEEK_SET, Int64(bitPattern: start))
            case .End(let end): (SEEK_END, end)
            case .Current(let current): (SEEK_CUR, current)
            }
        let moved = lseek(fd, off_t(offset), whence)
        if moved == -1 { return .err(IoError(code: errno)) }
        return .ok(Swift.UInt64(bitPattern: Int64(moved)))
    }

    /// `buffer_capacity_required`: what is left of the file past its position, where both are
    /// known.
    var capacityRequired: Swift.Int? {
        guard case .ok(let found) = metadata, case .ok(let position) = seek(.Current(0)) else { return nil }
        return Swift.Int(truncatingIfNeeded: found.len > position ? found.len - position : 0)
    }

    func syncAll() -> RustResult<(), IoError> {
        #if canImport(Darwin)
            FsCalls.unit(FsCalls.retried { fcntl(fd, F_FULLFSYNC) })
        #else
            FsCalls.unit(FsCalls.retried { fsync(fd) })
        #endif
    }

    func syncData() -> RustResult<(), IoError> {
        #if canImport(Darwin)
            FsCalls.unit(FsCalls.retried { fcntl(fd, F_FULLFSYNC) })
        #else
            FsCalls.unit(FsCalls.retried { fdatasync(fd) })
        #endif
    }

    /// `truncate`: a length past `i64::MAX` refused as its conversion is.
    func setLen(_ size: Swift.UInt64) -> RustResult<(), IoError> {
        guard let length = Int64(exactly: size) else {
            return .err(IoError(repr: .custom(kind: "InvalidInput", error: Box(TryFromIntError(.posOverflow).dynError))))
        }
        return FsCalls.unit(FsCalls.retried { ftruncate(fd, off_t(length)) })
    }

    /// `try_clone`: a second descriptor of the same open file, as `F_DUPFD_CLOEXEC` makes one
    /// at 3 or past it.
    func tryClone() -> RustResult<FsFile, IoError> {
        switch FsCalls.checked(fcntl(fd, F_DUPFD_CLOEXEC, 3)) {
        case .ok(let duplicate): return .ok(FsFile(fd: duplicate))
        case .err(let error): return .err(error)
        }
    }

    func setPermissions(_ permissions: FsPermissions) -> RustResult<(), IoError> {
        FsCalls.unit(FsCalls.retried { fchmod(fd, mode_t(truncatingIfNeeded: permissions.mode)) })
    }

    /// `flock` of `operation`, which a lock another holds keeps waiting unless it does not block.
    func flocked(_ operation: Int32) -> RustResult<(), IoError> {
        FsCalls.unit(FsCalls.checked(flock(fd, operation)))
    }

    func tried(_ operation: Int32) -> RustResult<(), FsTryLockError> {
        switch flocked(operation | LOCK_NB) {
        case .ok: return .ok(())
        case .err(let error) where IoError.kind(error) == "WouldBlock": return .err(.WouldBlock)
        case .err(let error): return .err(.Error(error))
        }
    }

    /// `set_times`: each time set, and one left out kept as the file has it.
    func setTimes(_ times: FsFileTimes) -> RustResult<(), IoError> {
        let converted: [timespec]
        switch times.timespecs() {
        case .ok(let both): converted = both
        case .err(let error): return .err(error)
        }
        return FsCalls.unit(FsCalls.checked(futimens(fd, converted)))
    }
}

private func readDescriptor(_ fd: Int32, _ buffer: UnsafeMutableRawBufferPointer) -> Swift.Int {
    Swift.Int(read(fd, buffer.baseAddress, buffer.count))
}

private func writeDescriptor(_ fd: Int32, _ buffer: UnsafeRawBufferPointer) -> Swift.Int {
    Swift.Int(write(fd, buffer.baseAddress, buffer.count))
}

/// `fs::TryLockError`: the error a lock failed with, or a lock another holds.
public enum FsTryLockError {
    case Error(IoError)
    case WouldBlock

    public var variant: Swift.Int {
        switch self {
        case .Error: 0
        case .WouldBlock: 1
        }
    }

    /// What a pattern of `Error` binds, read, and written through a `ref mut` binding.
    public var errorValue: IoError {
        get {
            guard case .Error(let error) = self else { fatalError("rydshift: the error of a `TryLockError` of none") }
            return error
        }
        set {
            guard case .Error = self else { fatalError("rydshift: the error of a `TryLockError` of none") }
            self = .Error(newValue)
        }
    }

    /// Its drop: the error's, where it holds one.
    public func drop() throws(Panic) {
        if case .Error(let error) = self { try error.drop() }
    }
}

/// `fs::FileTimes`: the access and modification times to set.
public struct FsFileTimes {
    var accessed: SystemTime?
    var modified: SystemTime?

    /// Each time as `futimens` takes it, one left out `UTIME_OMIT`; a time `timespec` cannot hold
    /// refused as Rust's `to_timespec` refuses it.
    func timespecs() -> RustResult<[timespec], IoError> {
        var converted: [timespec] = []
        for time in [accessed, modified] {
            guard let time else {
                #if canImport(Darwin)
                    converted.append(timespec(tv_sec: 0, tv_nsec: Swift.Int(UTIME_OMIT)))
                #else
                    converted.append(timespec(tv_sec: 0, tv_nsec: rydshift_utime_omit()))
                #endif
                continue
            }
            guard let seconds = Swift.Int(exactly: time.time.seconds) else {
                let text = time > SystemTime.UNIX_EPOCH ? "timestamp is too large to set as a file time" : "timestamp is too small to set as a file time"
                return .err(IoError(kind: "InvalidInput", message: text))
            }
            converted.append(timespec(tv_sec: seconds, tv_nsec: Swift.Int(time.time.nanos)))
        }
        return .ok(converted)
    }
}
