import Synchronization
#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `panic::PanicHookInfo`: what the hook is told of a panic.
public final class PanicHookInfo {
    let panic: Panic
    let panicLocation: Location

    init(_ panic: Panic, at location: Location) {
        self.panic = panic
        self.panicLocation = location
    }

    /// `PanicHookInfo::payload`: the payload, as `&(dyn Any + Send)`.
    public var payload: DynAny { panic.payloadObject }

    /// `PanicHookInfo::location`: where the panic began, which Rust's gives as an option.
    public func location() -> Location? { panicLocation }

    /// `PanicHookInfo::payload_as_str`: the message, where the payload is text.
    public var payloadAsStr: Str? {
        switch panic.payload {
        case .literal, .formatted: return Str(bytes: panic.message[...])
        case .value: return nil
        }
    }
}

/// The panic hook, which every panic runs on its thread as it begins: Rust's default, or one
/// `set_hook` installed, behind a lock every panic reads and `set_hook` writes, as Rust's is.
enum PanicHook {
    enum Installed {
        case standard
        case custom(Owning<PanicHookInfo, ()>)
    }

    // Read and written only under `lock`.
    nonisolated(unsafe) static var installed = Installed.standard
    static let lock = ReadWriteLock()
    /// Whether no panic has written Rust's note on backtraces yet.
    static let firstPanic = Atomic<Swift.Bool>(true)

    /// Runs the hook for `panic`, as the thread that panicked: `thread::panicking` is true in it,
    /// and a panic inside it aborts the process.
    static func run(_ panic: Panic) {
        guard let location = panic.location else { return }
        let state = ThreadState.current
        if state.inHook {
            Io.writeStderr(
                Array("panicked:\n".utf8) + panic.message
                    + Array("\nthread panicked while processing panic. aborting.\n".utf8))
            Io.abort()
        }
        state.inHook = true
        let info = PanicHookInfo(panic, at: location)
        lock.read {
            Panics.$unwinds.withValue(Panics.unwinds + 1) {
                switch installed {
                case .standard:
                    if Process.entryPanicFile != nil {
                        Process.entryHookLocation.withLock { (seen: inout Location?) in seen = location }
                    }
                    standard(info)
                case .custom(let hook):
                    do throws(Panic) {
                        try hook.call(info)
                    } catch {
                        Io.writeStderr(Array("thread panicked while processing panic. aborting.\n".utf8))
                        Io.abort()
                    }
                }
            }
        }
        state.inHook = false
    }

    /// Rust's default hook: the report on standard error, naming the thread, followed for the
    /// process's first panic by the note on backtraces. Only a program's binary writes it.
    static func standard(_ info: PanicHookInfo) {
        guard Panics.reporting else { return }
        Io.writeStderr(Panics.report(info.panic, at: info.panicLocation, threadName, threadId))
        if firstPanic.exchange(false, ordering: .relaxed) {
            Io.writeStderr(
                Array("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n".utf8))
        }
    }

    /// The calling thread's name as a report writes it.
    static var threadName: [UInt8] {
        guard let name = ThreadState.current.thread.name else { return Array("<unnamed>".utf8) }
        return Array(name.bytes)
    }

    /// The operating system's identifier for the calling thread.
    static var threadId: UInt64 {
        #if canImport(Darwin)
            var id: UInt64 = 0
            _ = pthread_threadid_np(nil, &id)
            return id
        #else
            return UInt64(pthread_self())
        #endif
    }

    /// `panic::set_hook`: `hook` runs for every panic from now on, and the one it replaces is
    /// dropped once it is out of the lock.
    static func set(_ hook: Owning<PanicHookInfo, ()>) throws(Panic) {
        if Panics.panicking {
            try Panics.raise("cannot modify the panic hook from a panicking thread", at: StdLocations.current.library.panicSetHook)
        }
        let previous = lock.write { () -> Installed in
            let previous = installed
            installed = .custom(hook)
            return previous
        }
        if case .custom(let replaced) = previous {
            try replaced.drop()
        }
    }

    /// `panic::take_hook`: the hook, with Rust's default left in its place.
    static func take() throws(Panic) -> Owning<PanicHookInfo, ()> {
        if Panics.panicking {
            try Panics.raise("cannot modify the panic hook from a panicking thread", at: StdLocations.current.library.panicTakeHook)
        }
        let previous = lock.write { () -> Installed in
            let previous = installed
            installed = .standard
            return previous
        }
        switch previous {
        case .standard:
            return Owning<PanicHookInfo, ()>(
                { (info: PanicHookInfo) throws(Panic) -> () in standard(info) }, drop: nil)
        case .custom(let hook):
            return hook
        }
    }
}

extension Panics {
    /// `panic::set_hook`.
    public static func setHook(_ hook: Owning<PanicHookInfo, ()>) throws(Panic) {
        try PanicHook.set(hook)
    }

    /// `panic::take_hook`.
    public static func takeHook() throws(Panic) -> Owning<PanicHookInfo, ()> {
        try PanicHook.take()
    }

    /// `panic::catch_unwind`: what `body` gives, or the payload of a panic that unwinds out of it.
    @discardableResult
    public static func catchUnwind<Result>(_ body: () throws(Panic) -> Result) -> RustResult<Result, Box<DynAny>> {
        do throws(Panic) {
            return .ok(try body())
        } catch let panic {
            let payload = panic.payloadObject
            if let location = panic.location {
                return .err(Box(payload.located(at: location)))
            }
            return .err(Box(payload))
        }
    }

    /// `catch_unwind` of a closure that owns a value with glue, which it drops once it returns.
    @discardableResult
    public static func catchUnwind<Result>(_ body: Owning<Result>) -> RustResult<Result, Box<DynAny>> {
        catchUnwind(Threads.consumed(body))
    }

    /// `panic::resume_unwind`: unwinds with `payload`, which the hook already reported. Where
    /// the program aborts on a panic, it aborts where it is, and runs no hook.
    public static func resumeUnwind(_ payload: Box<DynAny>) throws(Panic) -> Never {
        switch strategy {
        case .unwind:
            throw carrying(payload.value, at: payload.value.panicLocation)
        case .abort, .immediateAbort:
            Io.abort()
        }
    }

    /// `panic::panic_any`: panics with `payload`, which the hook reports.
    public static func panicAny(_ payload: DynAny, at location: Location) throws(Panic) -> Never {
        let panic = carrying(payload, at: location)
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

    /// A panic of `payload`, reported as it begins: its text, where it is the `&str` or the
    /// `String` a panic's message is, and otherwise the value, which Rust reports as
    /// `Box<dyn Any>`.
    static func carrying(_ payload: DynAny, at location: Location?) -> Panic {
        if let text = payload.downcastRef(TypeId.staticStr, Str.self) {
            return Panic(raised: Array(text.bytes), .literal, at: location)
        }
        if let text = payload.downcastRef(TypeId.string, RustString.self) {
            return Panic(raised: text.bytes, .formatted, at: location)
        }
        return Panic(raised: Array("Box<dyn Any>".utf8), .value(PanicValue(payload)), at: location)
    }
}
