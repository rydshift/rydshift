/// A Rust panic as it unwinds: what `panic!`, and every check of the standard library that
/// fails, throws. Its message is the text the panic was given, as UTF-8, or `Box<dyn Any>` for a
/// payload that is no text.
public struct Panic: Error {
    public let message: [UInt8]
    public let location: Location?
    /// Whether it is what a future dropped while suspended unwinds its body with, which no
    /// program sees.
    public let dropped: Swift.Bool
    /// What Rust's payload is: the `&'static str` or the `String` of its message, or a value.
    public let payload: PanicPayload
    /// Whether the hook has run for it: where it began, or never, for what `resume_unwind`
    /// throws again.
    let reported: Swift.Bool

    /// A panic the hook has not seen, of a message formatted as a `String`.
    public init(_ message: Swift.String, at location: Location) {
        self.init(bytes: Array(message.utf8), at: location)
    }

    public init(bytes: [UInt8], at location: Location) {
        self.message = bytes
        self.location = location
        self.dropped = false
        self.payload = .formatted
        self.reported = false
    }

    /// A panic of `message` and `payload`, which the hook reports as it is raised.
    init(raised message: [UInt8], _ payload: PanicPayload, at location: Location?) {
        self.message = message
        self.location = location
        self.dropped = false
        self.payload = payload
        self.reported = true
    }

    private init(droppedFuture: ()) {
        self.message = []
        self.location = Location(file: "<dropped future>", line: 0, column: 0)
        self.dropped = true
        self.payload = .formatted
        self.reported = true
    }

    /// What a future dropped while suspended unwinds its body with from where it stopped.
    public static let droppedFuture = Panic(droppedFuture: ())

    /// The payload as Rust's `Box<dyn Any + Send>` holds it, which a join or `catch_unwind` gives
    /// and the hook is handed.
    public var payloadObject: DynAny {
        switch payload {
        case .literal:
            return DynAny(TypeId.staticStr, shared: Str(bytes: message[...]), {}, RustLayout.text)
        case .formatted:
            return DynAny(TypeId.string, shared: RustString(bytes: message), {}, RustLayout.string)
        case .value(let value):
            return value.object
        }
    }

    /// Drops the payload, as whoever holds Rust's `Box<dyn Any + Send>` last drops it: only a
    /// value `panic_any` or `resume_unwind` carries has glue.
    public func dropPayload() throws(Panic) {
        if case .value(let value) = payload {
            try value.object.drop()
        }
    }
}

/// What a panic carries, as Rust's payload is chosen: the message of a `panic!` that formats
/// nothing is its `&'static str`, one that formats is a `String`, and `panic_any` carries any
/// value.
public enum PanicPayload: Sendable {
    case literal
    case formatted
    case value(PanicValue)
}

/// The value `panic_any` panicked with, as the `dyn Any` that owns it, `Send` as Rust's payload
/// is, so a join on another thread takes it.
public final class PanicValue: @unchecked Sendable {
    // Shared across threads safely: Rust's payload is `Send`, and only one thread holds a panic.
    let object: DynAny

    init(_ object: DynAny) {
        self.object = object
    }
}

/// The identity of `&'static str`, a literal panic message's payload: the runtime makes payloads
/// of it, so the program hands the runtime its hash, and the back end hands this to the program's
/// `Any` of it.
public enum StaticStrIdentity: TypeIdentity {
    public static func id() -> TypeId { StdLocations.current.payloads.staticStr }
}

/// The identity of `String`, a formatted panic message's payload, handed on as `&'static str`'s is.
public enum StringIdentity: TypeIdentity {
    public static func id() -> TypeId { StdLocations.current.payloads.string }
}

extension TypeId {
    static var staticStr: TypeId { StaticStrIdentity.id() }
    static var string: TypeId { StringIdentity.id() }
}

/// The identities of the types the runtime makes a panic's payload of, rustc's hashes of them,
/// which only the program's build knows.
public struct PayloadIdentities: Sendable {
    public let staticStr: TypeId
    public let string: TypeId

    public init(staticStr: TypeId, string: TypeId) {
        self.staticStr = staticStr
        self.string = string
    }

    /// Two identities apart from each other, for a table no build wrote: the runtime's own tests
    /// and oracles, which tell payloads apart and never read their hash.
    public static let apart = PayloadIdentities(
        staticStr: TypeId(low: 0, high: 0), string: TypeId(low: 1, high: 0))
}

/// A panic's message as the runtime writes it: a literal is Rust's `&'static str` payload, and
/// one that interpolates its `String`, as `panic!` makes each.
public struct PanicMessage: ExpressibleByStringInterpolation {
    let text: Swift.String
    let payload: PanicPayload

    public init(stringLiteral value: Swift.String) {
        text = value
        payload = .literal
    }

    public init(stringInterpolation: DefaultStringInterpolation) {
        text = Swift.String(stringInterpolation: stringInterpolation)
        payload = .formatted
    }
}

/// What a panic does, as the program's `panic` strategy says.
enum PanicStrategy {
    case unwind
    /// Reported by the hook, then the process aborts where it is.
    case abort
    /// The process aborts where it is, and nothing reports it.
    case immediateAbort
}

public enum Panics {
    // Written once as the program starts, before it runs a thread.
    nonisolated(unsafe) static var strategy = PanicStrategy.unwind
    /// Whether Rust's default hook writes its report: in a program's binary. A library's caller
    /// sees panics thrown, and an entry the conformance runner calls reports nothing.
    nonisolated(unsafe) static var reporting = false
    /// How many panics are unwinding through destructors on this thread, as `thread::panicking`
    /// is the thread's own: a task-local outside a task is the thread's.
    @TaskLocal static var unwinds = 0

    /// `thread::panicking`: whether what runs is a destructor a panic unwinds through, or the
    /// panic hook, which is all a panic runs before something catches it.
    public static var panicking: Swift.Bool { unwinds > 0 }

    /// The program's main thread reports its panics.
    public static func reportPanics() {
        reporting = true
    }

    /// Every panic of the program is reported and aborts the process where it is.
    public static func abortOnPanic() {
        strategy = .abort
    }

    /// Every panic of the program aborts the process where it is, and nothing reports it.
    public static func abortImmediatelyOnPanic() {
        strategy = .immediateAbort
    }

    /// Panics with `message`, its payload as the runtime wrote it.
    public static func raise(_ message: PanicMessage, at location: Location) throws(Panic) -> Never {
        try raise(bytes: Array(message.text.utf8), message.payload, at: location)
    }

    /// Panics with `message`, as `core::panicking::panic` does: a `&'static str`.
    public static func raise(_ message: Str, at location: Location) throws(Panic) -> Never {
        try raise(bytes: Array(message.bytes), .literal, at: location)
    }

    /// Panics with `message` displayed, as `Option::expect` does: a `String`.
    public static func raise(displayed message: Str, at location: Location) throws(Panic) -> Never {
        try raise(bytes: Array(message.bytes), .formatted, at: location)
    }

    /// Panics with the text `arguments` write: a `&'static str` where they format nothing, as
    /// `Arguments::as_str` gives one.
    public static func raise(_ arguments: Arguments, at location: Location) throws(Panic) -> Never {
        try raise(bytes: arguments.text(), arguments.literal ? .literal : .formatted, at: location)
    }

    /// Panics with `message`: the hook reports it where it begins, then it unwinds, or the process
    /// aborts as the strategy says.
    public static func raise(
        bytes message: [UInt8], _ payload: PanicPayload = .formatted, at location: Location
    ) throws(Panic)
        -> Never
    {
        let panic = Panic(raised: message, payload, at: location)
        switch strategy {
        case .unwind:
            PanicHook.run(panic)
            throw panic
        case .abort:
            PanicHook.run(panic)
            Io.abort()
        case .immediateAbort:
            Io.abort()
        }
    }

    /// The report of a panic as Rust's default hook writes it, but for where it began, which the
    /// generated code does not know: a line naming the thread, then the message.
    static func report(
        _ panic: Panic, at location: Location, _ thread: [UInt8], _ id: UInt64
    ) -> [UInt8] {
        Array("\nthread '".utf8) + thread + Array("' (\(id)) panicked at ".utf8)
            + locationText(location) + Array(":\n".utf8) + panic.message + [0x0A]
    }

    static func locationText(_ location: Location) -> [UInt8] {
        location.fileBytes
            + Array(":\(location.line()):\(location.column())".utf8)
    }

    /// Runs `cleanup`, the destructors a scope runs while `thrown` unwinds through it. A panic
    /// out of one of them ends the process, as Rust aborts on a panic in a destructor during
    /// cleanup.
    public static func unwinding(_ thrown: Panic, _ cleanup: () throws(Panic) -> Void) {
        $unwinds.withValue(unwinds + 1) {
            do throws(Panic) {
                try cleanup()
            } catch {
                abortInCleanup()
            }
        }
    }

    /// Runs `cleanup`, the destructors a scope of an async body runs while `thrown` unwinds
    /// through it, and gives what goes on unwinding. Where `thrown` is the drop of the body's
    /// future, a destructor's panic is a panic of that drop, which goes on unwinding in its place;
    /// a panic out of a destructor while a panic unwinds ends the process, as `unwinding` does.
    public static func unwound(_ thrown: Panic, _ cleanup: () throws(Panic) -> Void) -> Panic {
        // The drop of a suspended future is no panic.
        let unwinding = thrown.dropped ? 0 : 1
        return $unwinds.withValue(unwinds + unwinding) { () -> Panic in
            do throws(Panic) {
                try cleanup()
            } catch let second {
                if !thrown.dropped {
                    abortInCleanup()
                }
                return second
            }
            return thrown
        }
    }

    /// Drops the payload of the panic that ended the main thread, as Rust's runtime does before
    /// the process ends with it; a panic of that drop aborts.
    public static func dispose(_ panic: Panic) {
        do throws(Panic) {
            try panic.dropPayload()
        } catch {
            Io.writeStderr(Array("fatal runtime error: drop of the panic payload panicked, aborting\n".utf8))
            Io.abort()
        }
    }

    /// A panic that cannot unwind, as `panic_nounwind` begins one: the hook is handed `message`,
    /// a `&'static str`, begun at `location`, and the process aborts.
    public static func raiseNonUnwinding(_ message: Swift.String, at location: Location) -> Never {
        if case .immediateAbort = strategy { Io.abort() }
        PanicHook.run(Panic(raised: Array(message.utf8), .literal, at: location))
        Io.writeStderr(Array("thread caused non-unwinding panic. aborting.\n".utf8))
        Io.abort()
    }

    /// The hook reported both panics as each began; Rust panics a third time, which cannot
    /// unwind, and aborts.
    static func abortInCleanup() -> Never {
        PanicHook.run(Panic(
            raised: Array("panic in a destructor during cleanup".utf8), .literal,
            at: StdLocations.current.library.panicInCleanup))
        Io.writeStderr(Array("thread caused non-unwinding panic. aborting.\n".utf8))
        Io.abort()
    }
}

extension Panics {
    /// Where a `match` would be left by no arm, which Rust has checked never happens.
    public static func unmatched() -> Never {
        fatalError("rydshift: a match that no arm matched")
    }

    /// `hint::unreachable_unchecked` reached, which Rust leaves undefined.
    public static func unreachableUnchecked() -> Never {
        fatalError("rydshift: code its author promised is never reached was reached")
    }

    /// The value of a constant or a static, which Rust evaluated as it compiled, so that it
    /// never panics where it runs.
    public static func evaluated<Element>(_ initializer: () throws(Panic) -> Element) -> Element {
        do {
            return try initializer()
        } catch {
            fatalError("rydshift: a constant that panicked, which Rust evaluated as it compiled")
        }
    }
}

extension Panics {
    /// `core::panicking::assert_failed`: panics with what Rust writes of a failed `assert_eq!`,
    /// `assert_ne!` or `assert_matches!`: the comparison, the message where one was given, and
    /// what each side's `Debug` writes.
    public static func assertFailed(
        _ comparison: StaticString, _ left: Argument, _ right: Argument, _ message: Arguments?,
        at location: Location
    ) throws(Panic) -> Never {
        let compared = comparison.withUTF8Buffer { buffer in Array(buffer) }
        var text = Array("assertion `left ".utf8) + compared + Array(" right` failed".utf8)
        if let message {
            text += Array(": ".utf8) + (try message.text())
        }
        text += Array("\n  left: ".utf8) + (try debugged(left))
        text += Array("\n right: ".utf8) + (try debugged(right))
        try raise(bytes: text, at: location)
    }

    /// What `argument` writes in a placeholder that asks nothing of it.
    private static func debugged(_ argument: Argument) throws(Panic) -> [UInt8] {
        let placeholder = Placeholder(
            argument: 0, fill: " ", align: nil, signPlus: false, signMinus: false,
            alternate: false, zeroPad: false, debugHex: nil, width: nil, precision: nil)
        return try Arguments([.placeholder(placeholder)], [argument]).text()
    }
}
