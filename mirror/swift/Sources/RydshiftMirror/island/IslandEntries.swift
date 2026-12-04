/// What the support of one crate key exports beside the crate's own functions
/// (`rydshift_island/src/support.rs`): how the last call on this thread ended, its message and the
/// location of its panic, and
/// the bytes of a call's arguments and of its answer, and the island's standard output, which
/// the program writes through once it calls into the island (`Io.route`), what the program
/// calls the thread that calls, which an island that aborts reports a panic on, and the
/// formatting, the source and the release of an error trait object it keeps.
public struct IslandEntries {
    /// The crate's key, which the support's exports are named under.
    public let key: StaticString
    public let outcome: @convention(c) () -> UInt32
    public let message: @convention(c) () -> UnsafePointer<UInt8>?
    public let messageLength: @convention(c) () -> Swift.UInt
    public let locationFile: @convention(c) () -> UnsafePointer<UInt8>?
    public let locationFileLength: @convention(c) () -> Swift.UInt
    public let locationLine: @convention(c) () -> UInt32
    public let locationColumn: @convention(c) () -> UInt32
    public let input: @convention(c) (Swift.UInt) -> UnsafeMutablePointer<UInt8>?
    public let output: @convention(c) () -> UnsafePointer<UInt8>?
    public let outputLength: @convention(c) () -> Swift.UInt
    public let writeOut: @convention(c) () -> Void
    public let flushOut: @convention(c) () -> Void
    public let nameThread: @convention(c) () -> Void
    public let errorFormat: @convention(c) () -> Void
    public let errorSource: @convention(c) () -> Void
    public let errorRelease: @convention(c) (Swift.UInt) -> Void

    public init(
        key: StaticString,
        outcome: @escaping @convention(c) () -> UInt32,
        message: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        messageLength: @escaping @convention(c) () -> Swift.UInt,
        locationFile: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        locationFileLength: @escaping @convention(c) () -> Swift.UInt,
        locationLine: @escaping @convention(c) () -> UInt32,
        locationColumn: @escaping @convention(c) () -> UInt32,
        input: @escaping @convention(c) (Swift.UInt) -> UnsafeMutablePointer<UInt8>?,
        output: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        outputLength: @escaping @convention(c) () -> Swift.UInt,
        writeOut: @escaping @convention(c) () -> Void,
        flushOut: @escaping @convention(c) () -> Void,
        nameThread: @escaping @convention(c) () -> Void,
        errorFormat: @escaping @convention(c) () -> Void,
        errorSource: @escaping @convention(c) () -> Void,
        errorRelease: @escaping @convention(c) (Swift.UInt) -> Void
    ) {
        self.key = key
        self.outcome = outcome
        self.message = message
        self.messageLength = messageLength
        self.locationFile = locationFile
        self.locationFileLength = locationFileLength
        self.locationLine = locationLine
        self.locationColumn = locationColumn
        self.input = input
        self.output = output
        self.outputLength = outputLength
        self.writeOut = writeOut
        self.flushOut = flushOut
        self.nameThread = nameThread
        self.errorFormat = errorFormat
        self.errorSource = errorSource
        self.errorRelease = errorRelease
    }
}

/// How the last call into the island ended, as its support's `outcome` numbers it.
enum IslandOutcome {
    /// What the export gave back is its value.
    case returned
    /// The message is the panic's.
    case panicked
    /// The island could not do what the call needs of it; the message says what.
    case failed

    init?(_ number: UInt32) {
        switch number {
        case 0: self = .returned
        case 1: self = .panicked
        case 2: self = .failed
        default: return nil
        }
    }
}
