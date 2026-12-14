#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `process::Stdio`: what a stream of a child is.
public enum ProcessStdio: Sendable {
    case inherit
    case piped
    case null
    /// A file's descriptor, or that of a child's pipe, which the stream closes as it drops.
    case owned(Int32)
    /// A standard stream of the process, which nothing closes.
    case standard(Int32)

    public func drop() throws(Panic) { closed() }

    func closed() {
        if case .owned(let descriptor) = self { _ = close(descriptor) }
    }

    /// `Stdio { .. }`, which says nothing of the stream.
    public enum Debug: DebugWitness {
        public typealias Value = ProcessStdio

        public static func fmt(_ value: ProcessStdio, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Stdio")).finishNonExhaustive()
        }
    }

    /// What the platform's `Stdio` derives its `Debug` as, for the stream it stands for.
    func platformDebug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        func descriptor(_ name: StaticString, _ held: Int32) -> DynDebug {
            DynDebug { (inner: Formatter) throws(Panic) in
                try Formatter.debugStruct(
                    inner, Str(name), [(Str("fd"), DynDebug { (shown: Formatter) throws(Panic) in try Integer<Int32>.Debug.fmt(held, shown) })])
            }
        }
        switch self {
        case .inherit: return try formatter.written("Inherit")
        case .piped: return try formatter.written("MakePipe")
        case .null: return try formatter.written("Null")
        case .owned(let held):
            let file = DynDebug { (inner: Formatter) throws(Panic) in
                try Formatter.debugTuple(inner, Str("FileDesc"), [descriptor("OwnedFd", held)])
            }
            return try Formatter.debugTuple(formatter, Str("Fd"), [file])
        case .standard(let held):
            return try Formatter.debugTuple(formatter, Str("StaticFd"), [descriptor("BorrowedFd", held)])
        }
    }

    /// `From` of each thing the program holds a descriptor by.
    public enum FromFile: FromWitness {
        public static func from(_ value: FsFile) throws(Panic) -> ProcessStdio { .owned(value.fd) }
    }

    public enum FromChildStdin: FromWitness {
        public static func from(_ value: ProcessChildStdin) throws(Panic) -> ProcessStdio { .owned(value.fd) }
    }

    public enum FromChildStdout: FromWitness {
        public static func from(_ value: ProcessChildStdout) throws(Panic) -> ProcessStdio { .owned(value.fd) }
    }

    public enum FromChildStderr: FromWitness {
        public static func from(_ value: ProcessChildStderr) throws(Panic) -> ProcessStdio { .owned(value.fd) }
    }

    public enum FromStdout: FromWitness {
        public static func from(_ value: Stdout) throws(Panic) -> ProcessStdio { .standard(STDOUT_FILENO) }
    }

    public enum FromStderr: FromWitness {
        public static func from(_ value: Stderr) throws(Panic) -> ProcessStdio { .standard(STDERR_FILENO) }
    }
}

extension Process {
    public static func stdioInherit() -> ProcessStdio { .inherit }
    public static func stdioPiped() -> ProcessStdio { .piped }
    public static func stdioNull() -> ProcessStdio { .null }
}
