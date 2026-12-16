/// `core::panic::Location`: where a panic began, as Rust reports it.
public struct Location: Sendable, Equatable {
    /// Its file: a literal of the generated code, or what an island reports of its own panic.
    @usableFromInline enum File: Sendable, Equatable {
        case literal(StaticString)
        case received([UInt8])
        /// Where the standard library's own code calls a closure, which the runtime does not know.
        case libraryCall

        @usableFromInline static func == (left: File, right: File) -> Swift.Bool {
            left.bytes == right.bytes
        }

        var bytes: [UInt8] {
            switch self {
            case .literal(let text): text.withUTF8Buffer { (buffer: UnsafeBufferPointer<UInt8>) in Array(buffer) }
            case .received(let bytes): bytes
            case .libraryCall: unknownLibraryCall()
            }
        }
    }

    @usableFromInline let source: File
    @usableFromInline let lineNumber: UInt32
    @usableFromInline let columnNumber: UInt32

    @inlinable public init(file: StaticString, line: UInt32, column: UInt32) {
        self.source = .literal(file)
        self.lineNumber = line
        self.columnNumber = column
    }

    /// What the library hands a closure that takes the location of its call: a `#[track_caller]`
    /// closure that reads it ends the process, as the runtime cannot say where Rust's would be.
    public static let libraryCall = Location(source: .libraryCall)

    private init(source: File) {
        self.source = source
        self.lineNumber = 0
        self.columnNumber = 0
    }

    /// The location an island's panic reports, its file as the island wrote it.
    init(received file: [UInt8], line: UInt32, column: UInt32) {
        self.source = .received(file)
        self.lineNumber = line
        self.columnNumber = column
    }

    /// The file's bytes, as `Location::file` gives them.
    var fileBytes: [UInt8] { source.bytes }

    public func file() -> Str {
        Str(bytes: fileBytes[...])
    }

    @inlinable public func line() -> UInt32 { known.lineNumber }

    @inlinable public func column() -> UInt32 { known.columnNumber }

    /// Itself, where it is a location the runtime knows.
    @inlinable var known: Location {
        if case .libraryCall = source {
            unknownLibraryCall()
        }
        return self
    }
}

@usableFromInline @inline(never) func unknownLibraryCall() -> Never {
    fatalError(
        "rydshift: a `#[track_caller]` closure the standard library called read where it was called, which the runtime does not know")
}

extension Location {
    public enum Display: DisplayWitness {
        public typealias Value = Location

        public static func fmt(_ value: Location, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.pad(value.fileBytes) { return .err(error) }
            return try formatter.pad(Array(":\(value.lineNumber):\(value.columnNumber)".utf8))
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Location

        public static func fmt(_ value: Location, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(formatter, Str("Location"), [
                (Str("file"), DynDebug { (inner: Formatter) throws(Panic) in
                    try Str.Debug.fmt(value.file(), inner)
                }),
                (Str("line"), DynDebug { (inner: Formatter) throws(Panic) in
                    try Integer<UInt32>.Debug.fmt(value.lineNumber, inner)
                }),
                (Str("column"), DynDebug { (inner: Formatter) throws(Panic) in
                    try Integer<UInt32>.Debug.fmt(value.columnNumber, inner)
                }),
            ])
        }
    }

    public typealias Clone = Copied<Location>
    public typealias Copy = Copied<Location>
}

extension Location {
    /// The line of the impl of the function traits for a borrow, `&F` where `shared` and `&mut F`
    /// otherwise, that forwards a call made through the trait method whose line is `through`:
    /// where a borrow of a closure that tracks its caller reports it is called.
    public static func forwarded(_ through: Location, shared: Swift.Bool) -> Location {
        let library = StdLocations.current.library
        if through == library.fnCall { return library.fnRefCall }
        if through == library.fnMutCallMut { return shared ? library.fnRefCallMut : library.fnMutRefCallMut }
        if through == library.fnOnceCallOnce { return shared ? library.fnRefCallOnce : library.fnMutRefCallOnce }
        fatalError("rydshift: a borrow of a tracked closure called through no function trait")
    }
}
