/// A Rust panic as it unwinds: what `panic!`, and every check of the standard library that
/// fails, throws. Its message is the text the panic was given, as UTF-8.
public struct Panic: Error {
    public let message: [UInt8]
    /// Whether it is what a future dropped while suspended unwinds its body with, which no
    /// program sees.
    public let dropped: Swift.Bool

    public init(_ message: Swift.String) {
        self.message = Array(message.utf8)
        self.dropped = false
    }

    public init(bytes: [UInt8]) {
        self.message = bytes
        self.dropped = false
    }

    private init(droppedFuture: ()) {
        self.message = []
        self.dropped = true
    }

    /// What a future dropped while suspended unwinds its body with from where it stopped.
    public static let droppedFuture = Panic(droppedFuture: ())
}

/// What a panic does, as the program's `panic` strategy says.
enum PanicStrategy {
    case unwind
    /// Reported as Rust's default hook reports it, then the process aborts where it is.
    case abort
    /// The process aborts where it is, and nothing reports it.
    case immediateAbort
}

public enum Panics {
    nonisolated(unsafe) static var strategy = PanicStrategy.unwind
    /// Whether panics are reported as Rust's default hook reports them: in a program's main
    /// thread. A library's caller sees them thrown.
    nonisolated(unsafe) static var reporting = false
    /// How many panics are unwinding through destructors on this thread, or in this task, as
    /// `thread::panicking` is the thread's own.
    @TaskLocal static var unwinds = 0

    /// `thread::panicking`: whether what runs is a destructor a panic unwinds through, which is
    /// all a panic runs before it ends the thread, since nothing catches one.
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

    /// Panics with `message`.
    public static func raise(_ message: Swift.String) throws(Panic) -> Never {
        try raise(bytes: Array(message.utf8))
    }

    /// Panics with `message`, as `core::panicking::panic` does.
    public static func raise(_ message: Str) throws(Panic) -> Never {
        try raise(bytes: Array(message.bytes))
    }

    /// Panics with the text `arguments` write.
    public static func raise(_ arguments: Arguments) throws(Panic) -> Never {
        try raise(bytes: arguments.text())
    }

    public static func raise(bytes message: [UInt8]) throws(Panic) -> Never {
        switch strategy {
        case .unwind:
            throw Panic(bytes: message)
        case .abort:
            Io.writeStderr(report(message))
            Io.abort()
        case .immediateAbort:
            Io.abort()
        }
    }

    /// The report of a panic, as the program's main thread writes it.
    public static func report(_ message: [UInt8]) -> [UInt8] {
        Array("\nthread 'main' panicked:\n".utf8) + message + [0x0A]
    }

    /// Runs `cleanup`, the destructors a scope runs while `thrown` unwinds through it. A panic
    /// out of one of them ends the process, as Rust aborts on a panic in a destructor during
    /// cleanup.
    public static func unwinding(_ thrown: Panic, _ cleanup: () throws(Panic) -> Void) {
        $unwinds.withValue(unwinds + 1) {
            do throws(Panic) {
                try cleanup()
            } catch let second {
                abortInCleanup(thrown, second)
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
                    abortInCleanup(thrown, second)
                }
                return second
            }
            return thrown
        }
    }

    static func abortInCleanup(_ first: Panic, _ second: Panic) -> Never {
        if reporting {
            Io.writeStderr(
                report(first.message) + report(second.message)
                    + report(Array("panic in a destructor during cleanup".utf8)))
        }
        Io.writeStderr(Array("thread caused non-unwinding panic. aborting.\n".utf8))
        Io.abort()
    }
}

extension Panics {
    /// Where a `match` would be left by no arm, which Rust has checked never happens.
    public static func unmatched() -> Never {
        fatalError("rydshift: a match that no arm matched")
    }

    /// The value of a constant or a static, which Rust evaluated as it compiled, so that it
    /// never panics where it runs.
    public static func evaluated<T>(_ initializer: () throws(Panic) -> T) -> T {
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
        _ comparison: StaticString, _ left: Argument, _ right: Argument, _ message: Arguments?
    ) throws(Panic) -> Never {
        let compared = comparison.withUTF8Buffer { buffer in Array(buffer) }
        var text = Array("assertion `left ".utf8) + compared + Array(" right` failed".utf8)
        if let message {
            text += Array(": ".utf8) + (try message.text())
        }
        text += Array("\n  left: ".utf8) + (try debugged(left))
        text += Array("\n right: ".utf8) + (try debugged(right))
        try raise(bytes: text)
    }

    /// What `argument` writes in a placeholder that asks nothing of it.
    private static func debugged(_ argument: Argument) throws(Panic) -> [UInt8] {
        let placeholder = Placeholder(
            argument: 0, fill: " ", align: nil, signPlus: false, signMinus: false,
            alternate: false, zeroPad: false, debugHex: nil, width: nil, precision: nil)
        return try Arguments([.placeholder(placeholder)], [argument]).text()
    }
}
