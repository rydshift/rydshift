/// What the support of one crate key exports beside the crate's own functions
/// (`rydshift_island/src/support.rs`): how the last call on this thread ended, its message and the
/// location of its panic, the number of the program's panic it unwound through, and
/// the bytes of a call's arguments and of its answer, and the island's standard output, which
/// the program writes through once it calls into the island (`Io.route`), what the program
/// calls the thread that calls, which an island that aborts reports a panic on, and where the
/// program called a `#[track_caller]` function, which it reports such a panic at, the formatting,
/// the source, the description, the cause and the release of an error trait object it keeps, and
/// the counts of an allocation it shares with the program (`IslandShared.swift`).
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
    public let programPanic: @convention(c) () -> UInt64
    public let input: @convention(c) (Swift.UInt) -> UnsafeMutablePointer<UInt8>?
    public let output: @convention(c) () -> UnsafePointer<UInt8>?
    public let outputLength: @convention(c) () -> Swift.UInt
    public let writeOut: @convention(c) () -> Void
    public let flushOut: @convention(c) () -> Void
    public let nameThread: @convention(c) () -> Void
    public let callerSite: @convention(c) (UInt32, UInt32) -> Void
    public let errorFormat: @convention(c) () -> Void
    public let errorSource: @convention(c) () -> Void
    public let errorDescription: @convention(c) () -> Void
    public let errorCause: @convention(c) () -> Void
    public let errorRelease: @convention(c) (Swift.UInt) -> Void
    public let cellAct: @convention(c) () -> Void
    public let cellNews: @convention(c) () -> Void
    public let sharedHold: @convention(c) () -> Void
    public let sharedCounts: @convention(c) () -> Void
    public let sharedUpgrade: @convention(c) () -> Void

    public init(
        key: StaticString,
        outcome: @escaping @convention(c) () -> UInt32,
        message: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        messageLength: @escaping @convention(c) () -> Swift.UInt,
        locationFile: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        locationFileLength: @escaping @convention(c) () -> Swift.UInt,
        locationLine: @escaping @convention(c) () -> UInt32,
        locationColumn: @escaping @convention(c) () -> UInt32,
        programPanic: @escaping @convention(c) () -> UInt64,
        input: @escaping @convention(c) (Swift.UInt) -> UnsafeMutablePointer<UInt8>?,
        output: @escaping @convention(c) () -> UnsafePointer<UInt8>?,
        outputLength: @escaping @convention(c) () -> Swift.UInt,
        writeOut: @escaping @convention(c) () -> Void,
        flushOut: @escaping @convention(c) () -> Void,
        nameThread: @escaping @convention(c) () -> Void,
        callerSite: @escaping @convention(c) (UInt32, UInt32) -> Void,
        errorFormat: @escaping @convention(c) () -> Void,
        errorSource: @escaping @convention(c) () -> Void,
        errorDescription: @escaping @convention(c) () -> Void,
        errorCause: @escaping @convention(c) () -> Void,
        errorRelease: @escaping @convention(c) (Swift.UInt) -> Void,
        cellAct: @escaping @convention(c) () -> Void,
        cellNews: @escaping @convention(c) () -> Void,
        sharedHold: @escaping @convention(c) () -> Void,
        sharedCounts: @escaping @convention(c) () -> Void,
        sharedUpgrade: @escaping @convention(c) () -> Void
    ) {
        self.key = key
        self.outcome = outcome
        self.message = message
        self.messageLength = messageLength
        self.locationFile = locationFile
        self.locationFileLength = locationFileLength
        self.locationLine = locationLine
        self.locationColumn = locationColumn
        self.programPanic = programPanic
        self.input = input
        self.output = output
        self.outputLength = outputLength
        self.writeOut = writeOut
        self.flushOut = flushOut
        self.nameThread = nameThread
        self.callerSite = callerSite
        self.errorFormat = errorFormat
        self.errorSource = errorSource
        self.errorDescription = errorDescription
        self.errorCause = errorCause
        self.errorRelease = errorRelease
        self.cellAct = cellAct
        self.cellNews = cellNews
        self.sharedHold = sharedHold
        self.sharedCounts = sharedCounts
        self.sharedUpgrade = sharedUpgrade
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
    /// The program's code panicked in a method of a proxy, and the island unwound as it would:
    /// the program keeps the panic by the number `programPanic` gives.
    case program

    init?(_ number: UInt32) {
        switch number {
        case 0: self = .returned
        case 1: self = .panicked
        case 2: self = .failed
        case 3: self = .program
        default: return nil
        }
    }
}
