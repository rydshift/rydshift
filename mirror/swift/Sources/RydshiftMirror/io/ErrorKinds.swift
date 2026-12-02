// The order `io::ErrorKind` declares its kinds in, which its derived comparisons and hash read.

extension IoError {
    /// Each kind's discriminant: where `ErrorKind` declares it.
    static let discriminants: [Swift.String: Swift.Int] = Dictionary(
        uniqueKeysWithValues: [
            "NotFound", "PermissionDenied", "ConnectionRefused", "ConnectionReset", "HostUnreachable",
            "NetworkUnreachable", "ConnectionAborted", "NotConnected", "AddrInUse", "AddrNotAvailable",
            "NetworkDown", "BrokenPipe", "AlreadyExists", "WouldBlock", "NotADirectory", "IsADirectory",
            "DirectoryNotEmpty", "ReadOnlyFilesystem", "FilesystemLoop", "StaleNetworkFileHandle",
            "InvalidInput", "InvalidData", "TimedOut", "WriteZero", "StorageFull", "NotSeekable",
            "QuotaExceeded", "FileTooLarge", "ResourceBusy", "ExecutableFileBusy", "Deadlock",
            "CrossesDevices", "TooManyLinks", "InvalidFilename", "ArgumentListTooLong", "Interrupted",
            "Unsupported", "UnexpectedEof", "OutOfMemory", "InProgress", "TooManyOpenFiles",
            "InputOutputError", "Other", "Uncategorized",
        ].enumerated().map { (entry: (offset: Swift.Int, element: Swift.String)) in (entry.element, entry.offset) })

    static func discriminant(of kind: Swift.String) -> Swift.Int {
        guard let discriminant = discriminants[kind] else {
            fatalError("rydshift: an io::ErrorKind Rust does not declare: \(kind)")
        }
        return discriminant
    }

    /// The derived `PartialOrd` and `Ord` of `ErrorKind`, by discriminant.
    public enum ErrorKindOrd: PartialOrdWitness, OrdWitness {
        public typealias Value = Swift.String
        public typealias Other = Swift.String
        public typealias Comparing = ErrorKindOrd

        public static func partialCmp(
            _ value: Swift.String, _ other: Swift.String, at location: Location
        ) throws(Panic) -> Ordering? {
            Ordering.of(discriminant(of: value), discriminant(of: other))
        }

        public static func cmp(_ value: Swift.String, _ other: Swift.String) throws(Panic) -> Ordering {
            Ordering.of(discriminant(of: value), discriminant(of: other))
        }
    }

    /// The derived `Hash` of `ErrorKind`, which writes its discriminant as an `isize`.
    public enum ErrorKindHash: HashWitness {
        public static func hash<State, Hashing: HasherWitness>(
            _ value: Swift.String, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, discriminant(of: value))
        }
    }
}
