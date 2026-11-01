#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `io::Error` in the forms of Rust's `Repr` the runtime gives: an operating system's error code,
/// what a thread's builder gives where the system cannot start the thread, and a kind and a
/// message of the library's own, as `const_error!` makes one.
public struct IoError: Sendable {
    enum Repr: Sendable {
        /// `Os`: the `errno` the system answered with.
        case os(Int32)
        /// `SimpleMessage`: the name of its `ErrorKind`, and its message.
        case simpleMessage(kind: Swift.String, message: Swift.String)
    }

    let repr: Repr

    init(code: Int32) {
        repr = .os(code)
    }

    init(kind: Swift.String, message: Swift.String) {
        repr = .simpleMessage(kind: kind, message: message)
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
            }
        }
    }

    /// `text` as a `str`.
    static func text(_ text: Swift.String) -> Str {
        Str(bytes: Array(text.utf8)[...])
    }

    /// The system's description of `code`, as Rust's `format_os_error` asks `strerror_r` for it
    /// into a buffer of 128 bytes.
    static func described(_ code: Int32) -> [UInt8] {
        var buffer = [CChar](repeating: 0, count: 128)
        let failed = buffer.withUnsafeMutableBufferPointer { (storage: inout UnsafeMutableBufferPointer<CChar>) in
            strerror_r(code, storage.baseAddress, storage.count) < 0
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
