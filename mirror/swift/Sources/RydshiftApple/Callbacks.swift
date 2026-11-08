import Foundation
import RydshiftMirror

/// Where the platform calls into Rust: a panic there has no Rust frame to unwind into, so it ends
/// the process as a panic that leaves `main` does.
public enum Boundary {
    /// Runs `body`, which the platform called.
    public static func entered<Output>(_ body: () throws(Panic) -> Output) -> Output {
        do {
            return try body()
        } catch let panic {
            Process.endWith(panic)
        }
    }
}

/// How the platform may call a closure: by the `Fn` trait of the closure behind it.
public enum CallbackKind {
    case shared
    case exclusive
    case once
}

/// A Rust closure the platform calls. A call Rust's types rule out ends the process: an `FnMut`
/// while it runs, an `FnOnce` a second time, and any once what it owns is dropped. What it owns is
/// dropped once: as an `FnOnce`'s call ends, since the call consumes it; otherwise where Rust
/// drops what the binding was handed, for a closure the platform calls only during the binding's
/// call, and when the platform lets go of it, on the main thread.
public final class Callback<each Argument, Output> {
    let owning: Owning<repeat each Argument, Output>
    let kind: CallbackKind
    var running = false
    var called = false
    var dropped = false

    public init(_ owning: Owning<repeat each Argument, Output>, kind: CallbackKind) {
        self.owning = owning
        self.kind = kind
    }

    /// Calls the closure.
    public func call(_ argument: repeat each Argument) throws(Panic) -> Output {
        if kind == .once && called {
            fatalError("rydshift: the platform called an `FnOnce` callback a second time")
        }
        if dropped {
            fatalError("rydshift: the platform called a callback after the closure behind it was dropped")
        }
        if kind != .shared && running {
            fatalError("rydshift: the platform called an `FnMut` callback while it ran")
        }
        called = true
        running = true
        defer { running = false }
        guard kind == .once else { return try owning.call(repeat each argument) }
        let given: Output
        do {
            given = try owning.call(repeat each argument)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try drop() }
            throw panic
        }
        try drop()
        return given
    }

    /// Drops what the closure owns, where Rust drops what the binding was handed.
    public func drop() throws(Panic) {
        guard !dropped else { return }
        dropped = true
        try owning.drop()
    }

    deinit {
        guard !dropped else { return }
        dropped = true
        let held = MainBound(owning)
        // What it owns is dropped on the main thread, where the program's one thread is.
        if Thread.isMainThread {
            Boundary.entered { () throws(Panic) in try held.value.drop() }
        } else {
            DispatchQueue.main.async {
                Boundary.entered { () throws(Panic) in try held.value.drop() }
            }
        }
    }
}

/// A value only the main thread touches, handed through code that may run elsewhere: a callback
/// the platform calls on another thread, whose call hops to the main thread before Rust runs.
public struct MainBound<Value>: @unchecked Sendable {
    public let value: Value

    public init(_ value: Value) {
        self.value = value
    }
}

extension Boundary {
    /// Runs `body` on the main thread, after what the main thread was asked to run before it: a
    /// call of a callback the platform made on another thread. It is `Sendable`, holding what it
    /// reaches of the main thread's in a `MainBound`.
    public static func hop(_ body: @escaping @Sendable () throws(Panic) -> Void) {
        DispatchQueue.main.async {
            entered(body)
        }
    }

    /// Runs a callback synchronously on the main thread and returns what it gives.
    public static func hopReturning<Output>(
        _ body: @escaping @Sendable () throws(Panic) -> Output
    ) -> Output {
        if Thread.isMainThread {
            return entered(body)
        }
        return DispatchQueue.main.sync {
            entered(body)
        }
    }
}
