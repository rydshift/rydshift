#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
    import RydshiftSystem
#endif

/// `io::Error` in the forms of Rust's `Repr` the runtime gives: an operating system's error code,
/// what a thread's builder gives where the system cannot start the thread, and a kind and a
/// message of the library's own, as `const_error!` makes one.
public struct IoError: @unchecked Sendable {
    enum Repr {
        /// `Os`: the `errno` the system answered with.
        case os(Int32)
        /// `SimpleMessage`: the name of its `ErrorKind`, and its message.
        case simpleMessage(kind: Swift.String, message: Swift.String)
        /// `Simple`: an `ErrorKind` made into an error.
        case kind(Swift.String)
        /// `Custom`: its kind and the error it owns.
        case custom(kind: Swift.String, error: Box<DynError>)
    }

    let repr: Repr

    init(repr: Repr) {
        self.repr = repr
    }

    init(code: Int32) {
        repr = .os(code)
    }

    init(kind: Swift.String, message: Swift.String) {
        repr = .simpleMessage(kind: kind, message: message)
    }

    public static func fromKind(_ kind: Swift.String) -> IoError {
        IoError(repr: .kind(kind))
    }

    /// `Error::from_raw_os_error`.
    public static func fromRawOsError(_ code: Int32) -> IoError {
        IoError(code: code)
    }

    /// `Error::last_os_error`: the code `errno` holds.
    public static func lastOsError() -> IoError {
        IoError(code: errno)
    }

    /// `raw_os_error`.
    public static func rawOsError(_ error: IoError) -> Int32? {
        if case .os(let code) = error.repr { return code }
        return nil
    }

    public static func new(_ kind: Swift.String, _ error: Box<DynError>) -> IoError {
        IoError(repr: .custom(kind: kind, error: error))
    }

    public static func other(_ error: Box<DynError>) -> IoError {
        new("Other", error)
    }

    public static func kind(_ error: IoError) -> Swift.String {
        switch error.repr {
        case .os(let code): return kind(of: code)
        case .simpleMessage(let kind, _), .kind(let kind), .custom(let kind, _): return kind
        }
    }

    public static func getRef(_ error: IoError) -> DynError? {
        if case .custom(_, let inner) = error.repr { return inner.value }
        return nil
    }

    /// `get_mut`: the place of the custom error, in the box the error holds it in.
    public static func getMut(_ error: MutRef<IoError>) -> MutRef<DynError>? {
        guard case .custom(_, let inner) = error.value.repr else { return nil }
        return MutRef(get: { inner.value }, set: { element in inner.value = element })
    }

    public static func intoInner(_ error: IoError) -> Box<DynError>? {
        if case .custom(_, let inner) = error.repr { return inner }
        return nil
    }

    public func drop() throws(Panic) {
        if case .custom(_, let inner) = repr { try inner.value.drop() }
    }

    /// `io::Error::UNKNOWN_THREAD_COUNT`, what `available_parallelism` gives where the system
    /// counts no processor.
    static let unknownThreadCount = IoError(
        kind: "NotFound", message: "the number of hardware threads is not known for the target platform")

    /// As Rust's `Repr` writes each form: `Os { code: 35, kind: WouldBlock, message: "Resource
    /// temporarily unavailable" }`, and `Error { kind: NotFound, message: "..." }`.
    public enum Debug: DebugWitness {
        public typealias Value = IoError

        public static func fmt(_ value: IoError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value.repr {
            case .os(let code):
                return try DebugStruct(formatter, Str("Os"))
                    .field(Str("code"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try Integer<Int32>.Debug.fmt(code, inner)
                    })
                    .field(Str("kind"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try inner.writeStr(IoError.text(IoError.kind(of: code)))
                    })
                    .field(Str("message"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try inner.writeStr(Str(bytes: ([0x22] + IoError.described(code) + [0x22])[...]))
                    })
                    .finish()
            case .simpleMessage(let kind, let message):
                return try DebugStruct(formatter, Str("Error"))
                    .field(Str("kind"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try inner.writeStr(IoError.text(kind))
                    })
                    .field(Str("message"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try Str.Debug.fmt(IoError.text(message), inner)
                    })
                    .finish()
            case .kind(let kind):
                return try Formatter.debugTuple(
                    formatter, Str("Kind"),
                    [DynDebug { (inner: Formatter) throws(Panic) in
                        try ErrorKindDebug.fmt(kind, inner)
                    }])
            case .custom(let kind, let error):
                return try DebugStruct(formatter, Str("Custom"))
                    .field(Str("kind"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try ErrorKindDebug.fmt(kind, inner)
                    })
                    .field(Str("error"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try DynError.Debug.fmt(error.value, inner)
                    })
                    .finish()
            }
        }
    }

    /// `Resource temporarily unavailable (os error 35)`, written as it is, and a message of the
    /// library's padded as a `str`'s `Display` pads it.
    public enum Display: DisplayWitness {
        public typealias Value = IoError

        public static func fmt(_ value: IoError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value.repr {
            case .os(let code):
                return try formatter.writeStr(
                    Str(bytes: (IoError.described(code) + Array(" (os error \(code))".utf8))[...]))
            case .simpleMessage(_, let message):
                return try formatter.pad(Array(message.utf8))
            case .kind(let kind):
                return try ErrorKindDisplay.fmt(kind, formatter)
            case .custom(_, let error):
                return try DynError.Display.fmt(error.value, formatter)
            }
        }
    }

    public enum ErrorKindDebug: DebugWitness {
        public typealias Value = Swift.String

        public static func fmt(_ value: Swift.String, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(text(value))
        }
    }

    public enum ErrorKindDisplay: DisplayWitness {
        public typealias Value = Swift.String

        public static func fmt(_ value: Swift.String, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(text(description(of: value)))
        }
    }

    public enum Error: ErrorWitness {
        public typealias Value = IoError
        public typealias Bound0 = IoError.Debug
        public typealias Bound1 = IoError.Display

        public static func source(_ value: IoError) throws(Panic) -> DynError? {
            guard case .custom(_, let error) = value.repr else { return nil }
            return try error.value.source()
        }

        /// The custom error's own, which it may write apart from its source.
        public static func cause(_ value: IoError) throws(Panic) -> DynError? {
            guard case .custom(_, let error) = value.repr else { return nil }
            return try error.value.cause()
        }
    }

    /// `text` as a `str`.
    static func text(_ text: Swift.String) -> Str {
        Str(bytes: Array(text.utf8)[...])
    }

    static func description(of kind: Swift.String) -> Swift.String {
        switch kind {
        case "AddrInUse": return "address in use"
        case "AddrNotAvailable": return "address not available"
        case "AlreadyExists": return "entity already exists"
        case "ArgumentListTooLong": return "argument list too long"
        case "BrokenPipe": return "broken pipe"
        case "ConnectionAborted": return "connection aborted"
        case "ConnectionRefused": return "connection refused"
        case "ConnectionReset": return "connection reset"
        case "CrossesDevices": return "cross-device link or rename"
        case "Deadlock": return "deadlock"
        case "DirectoryNotEmpty": return "directory not empty"
        case "ExecutableFileBusy": return "executable file busy"
        case "FileTooLarge": return "file too large"
        case "HostUnreachable": return "host unreachable"
        case "Interrupted": return "operation interrupted"
        case "InvalidData": return "invalid data"
        case "InvalidFilename": return "invalid filename"
        case "InvalidInput": return "invalid input parameter"
        case "IsADirectory": return "is a directory"
        case "NetworkDown": return "network down"
        case "NetworkUnreachable": return "network unreachable"
        case "NotADirectory": return "not a directory"
        case "NotConnected": return "not connected"
        case "NotFound": return "entity not found"
        case "NotSeekable": return "seek on unseekable file"
        case "OutOfMemory": return "out of memory"
        case "PermissionDenied": return "permission denied"
        case "QuotaExceeded": return "quota exceeded"
        case "ReadOnlyFilesystem": return "read-only filesystem or storage medium"
        case "ResourceBusy": return "resource busy"
        case "StaleNetworkFileHandle": return "stale network file handle"
        case "StorageFull": return "no storage space"
        case "TimedOut": return "timed out"
        case "TooManyLinks": return "too many links"
        case "UnexpectedEof": return "unexpected end of file"
        case "Unsupported": return "unsupported"
        case "WouldBlock": return "operation would block"
        case "WriteZero": return "write zero"
        default: return "other error"
        }
    }

    /// The system's description of `code`, as Rust's `format_os_error` asks `strerror_r` for it
    /// into a buffer of 128 bytes.
    static func described(_ code: Int32) -> [UInt8] {
        var buffer = [CChar](repeating: 0, count: 128)
        let failed = buffer.withUnsafeMutableBufferPointer { (storage: inout UnsafeMutableBufferPointer<CChar>) -> Swift.Bool in
            guard let start = storage.baseAddress else { return true }
            #if canImport(Darwin)
                return strerror_r(code, start, storage.count) < 0
            #else
                return rydshift_strerror_r(code, start, storage.count) < 0
            #endif
        }
        if failed { return Array("strerror_r failure".utf8) }
        return buffer.prefix { (character: CChar) in character != 0 }.map { (character: CChar) in
            UInt8(bitPattern: character)
        }
    }

    /// The `ErrorKind` Rust's `decode_error_kind` gives `code`, by its name.
    static func kind(of code: Int32) -> Swift.String {
        switch code {
        case E2BIG: return "ArgumentListTooLong"
        case EADDRINUSE: return "AddrInUse"
        case EADDRNOTAVAIL: return "AddrNotAvailable"
        case EBUSY: return "ResourceBusy"
        case ECONNABORTED: return "ConnectionAborted"
        case ECONNREFUSED: return "ConnectionRefused"
        case ECONNRESET: return "ConnectionReset"
        case EDEADLK: return "Deadlock"
        case EDQUOT: return "QuotaExceeded"
        case EEXIST: return "AlreadyExists"
        case EFBIG: return "FileTooLarge"
        case EHOSTUNREACH: return "HostUnreachable"
        case EINTR: return "Interrupted"
        case EINVAL: return "InvalidInput"
        case EISDIR: return "IsADirectory"
        case ELOOP: return "FilesystemLoop"
        case ENOENT: return "NotFound"
        case ENOMEM: return "OutOfMemory"
        case ENOSPC: return "StorageFull"
        case EMLINK: return "TooManyLinks"
        case ENAMETOOLONG: return "InvalidFilename"
        case ENETDOWN: return "NetworkDown"
        case ENETUNREACH: return "NetworkUnreachable"
        case ENOTCONN: return "NotConnected"
        case ENOTDIR: return "NotADirectory"
        case ENOTEMPTY: return "DirectoryNotEmpty"
        case EPIPE: return "BrokenPipe"
        case EROFS: return "ReadOnlyFilesystem"
        case ESPIPE: return "NotSeekable"
        case ESTALE: return "StaleNetworkFileHandle"
        case ETIMEDOUT: return "TimedOut"
        case ETXTBSY: return "ExecutableFileBusy"
        case EXDEV: return "CrossesDevices"
        case EINPROGRESS: return "InProgress"
        case EMFILE, ENFILE: return "TooManyOpenFiles"
        case EIO: return "InputOutputError"
        case EACCES, EPERM: return "PermissionDenied"
        case ENOSYS: return "Unsupported"
        case EOPNOTSUPP, ENOTSUP: return "Unsupported"
        case EAGAIN: return "WouldBlock"
        default: return "Uncategorized"
        }
    }
}
