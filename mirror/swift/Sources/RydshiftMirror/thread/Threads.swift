#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// The functions of `std::thread`.
public enum Threads {
    /// `thread::spawn`: a thread running `body`, whose value `drop` drops where it has glue.
    @discardableResult
    public static func spawn<Element>(
        _ body: @escaping () throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> JoinHandle<Element> {
        try ThreadBuilder.expected(ThreadBuilder().spawned(body, drop))
    }

    /// `spawn` of a closure that owns a value with glue, which the thread drops once it returns.
    @discardableResult
    public static func spawn<Element>(
        _ body: Owning<Element>, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> JoinHandle<Element> {
        try ThreadBuilder.expected(ThreadBuilder().spawned(consumed(body), drop))
    }

    /// `thread::current`.
    public static func current() -> RustThread {
        ThreadState.current.thread
    }

    /// `thread::sleep`: `nanosleep` for the whole of `duration`, again where a signal ends it
    /// early, as Rust's does.
    public static func sleep(_ duration: RustDuration) {
        var seconds = duration.secs
        var nanoseconds = Swift.Int(duration.nanos)
        while seconds > 0 || nanoseconds > 0 {
            let chunk = Swift.min(seconds, Swift.UInt64(Swift.Int.max))
            var request = timespec(tv_sec: Swift.Int(chunk), tv_nsec: nanoseconds)
            seconds -= chunk
            nanoseconds = 0
            var remaining = timespec()
            while nanosleep(&request, &remaining) == -1 && errno == EINTR {
                request = remaining
            }
        }
    }

    /// `thread::sleep_ms`.
    public static func sleepMs(_ milliseconds: Swift.UInt32) {
        sleep(RustDuration.fromMillis(Swift.UInt64(milliseconds)))
    }

    /// `thread::park`: waits for the calling thread's token.
    public static func park() {
        current().parker.park()
    }

    /// `thread::park_timeout`.
    public static func parkTimeout(_ duration: RustDuration) {
        current().parker.park(for: duration)
    }

    /// `thread::scope`: runs `body` with a scope, waits for every thread it started, and gives
    /// what `body` gave. A panic of `body` goes on once they end, as `resume_unwind` does, and a
    /// thread that panicked with nothing to join it makes the scope panic at `location`, its
    /// caller's; `drop` drops what `body` gave as that panic unwinds, where it has glue.
    @discardableResult
    public static func scope<Element>(
        _ body: (ThreadScope) throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?,
        at location: Location
    ) throws(Panic) -> Element {
        let opened = ThreadScope()
        let result: Swift.Result<Element, Panic>
        do throws(Panic) {
            result = .success(try body(opened))
        } catch let panic {
            result = .failure(panic)
        }
        let panicked = opened.joinAll()
        switch result {
        case .failure(let panic):
            throw panic
        case .success(let value):
            guard panicked else { return value }
            do throws(Panic) {
                try Panics.raise("a scoped thread panicked", at: location)
            } catch let panic {
                if let drop {
                    Panics.unwinding(panic) { () throws(Panic) in try drop(value) }
                }
                throw panic
            }
        }
    }

    /// `scope` of a closure that owns a value with glue, which it drops once it returns.
    @discardableResult
    public static func scope<Element>(
        _ body: Owning<ThreadScope, Element>, drop: ((Element) throws(Panic) -> Void)?,
        at location: Location
    ) throws(Panic) -> Element {
        try scope(
            { (opened: ThreadScope) throws(Panic) -> Element in
                try Panics.withCleanup(
                    { () throws(Panic) -> Element in try body.call(opened) },
                    { () throws(Panic) in try body.drop() })
            }, drop: drop, at: location)
    }

    /// `body` as the function a thread runs: called, then dropped with what it still owns, as a
    /// panic unwinds too, as Rust's thread consumes its `FnOnce`.
    static func consumed<Element>(_ body: Owning<Element>) -> () throws(Panic) -> Element {
        { () throws(Panic) -> Element in
            try Panics.withCleanup(
                { () throws(Panic) -> Element in try body.call() },
                { () throws(Panic) in try body.drop() })
        }
    }

    /// What a join gives of a thread's `outcome`: its value, or its panic's payload.
    static func joined<Element>(_ outcome: ThreadOutcome<Element>?) -> RustResult<Element, Box<DynAny>> {
        switch outcome {
        case .some(.returned(let value)):
            return .ok(value)
        case .some(.panicked(let panic)):
            return .err(Box(panic.payloadObject))
        case .none:
            fatalError("rydshift: a thread joined twice, which its handle's move rules out")
        }
    }

    /// `duration` as the seconds and nanoseconds a timed wait takes.
    static func waited(_ duration: RustDuration) -> (Swift.Int, Swift.Int) {
        (Swift.Int(Swift.min(duration.secs, Swift.UInt64(Swift.Int.max))), Swift.Int(duration.nanos))
    }
}

/// `thread::Builder`: the name and the stack size of the thread it spawns.
public struct ThreadBuilder {
    var requestedName: [UInt8]?
    var requestedStack: Swift.UInt?

    /// `Builder::new`.
    public init() {}

    /// `Builder::name`.
    public func name(_ name: RustString) -> ThreadBuilder {
        var built = self
        built.requestedName = name.bytes
        return built
    }

    /// `Builder::stack_size`.
    public func stackSize(_ size: Swift.UInt) -> ThreadBuilder {
        var built = self
        built.requestedStack = size
        return built
    }

    /// `Builder::spawn`: the thread's handle, or the error the system refused it with.
    @discardableResult
    public func spawn<Element>(
        _ body: @escaping () throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<JoinHandle<Element>, IoError> {
        try spawned(body, drop)
    }

    @discardableResult
    public func spawn<Element>(
        _ body: Owning<Element>, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<JoinHandle<Element>, IoError> {
        try spawned(Threads.consumed(body), drop)
    }

    /// `Builder::spawn_scoped`.
    @discardableResult
    public func spawnScoped<Element>(
        _ scope: ThreadScope, _ body: @escaping () throws(Panic) -> Element,
        drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<ScopedJoinHandle<Element>, IoError> {
        try spawnedScoped(scope, body, drop)
    }

    @discardableResult
    public func spawnScoped<Element>(
        _ scope: ThreadScope, _ body: Owning<Element>, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<ScopedJoinHandle<Element>, IoError> {
        try spawnedScoped(scope, Threads.consumed(body), drop)
    }

    /// The handle of a thread `thread::spawn` and `Scope::spawn` start, which panic as Rust's
    /// `expect("failed to spawn thread")` does where the system refuses it.
    static func expected<Element>(_ spawned: RustResult<JoinHandle<Element>, IoError>) throws(Panic)
        -> JoinHandle<Element>
    {
        switch spawned {
        case .ok(let handle):
            return handle
        case .err(let refused):
            let sink = ByteSink()
            _ = try IoError.Debug.fmt(refused, Formatter(sink))
            try Panics.raise(
                bytes: Array("failed to spawn thread: ".utf8) + sink.bytes,
                at: StdLocations.current.library.threadSpawnFailure)
        }
    }

    func spawned<Element>(
        _ body: @escaping () throws(Panic) -> Element, _ drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<JoinHandle<Element>, IoError> {
        switch try started(body, drop, nil) {
        case .ok(let (packet, thread)):
            return .ok(JoinHandle(packet: packet, thread: thread))
        case .err(let refused):
            return .err(refused)
        }
    }

    func spawnedScoped<Element>(
        _ scope: ThreadScope, _ body: @escaping () throws(Panic) -> Element,
        _ drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> RustResult<ScopedJoinHandle<Element>, IoError> {
        switch try started(body, drop, scope) {
        case .ok(let (packet, thread)):
            return .ok(JoinHandle(packet: packet, thread: thread))
        case .err(let refused):
            return .err(refused)
        }
    }

    /// Starts the thread, as Rust's `spawn_unchecked` does: its handle and id made here, the
    /// scope told before it runs, and its outcome handed to the packet as it ends, before it
    /// drops its `thread_local!` values, which a join waits for as Rust's joins the system's
    /// thread.
    private func started<Element>(
        _ body: @escaping () throws(Panic) -> Element, _ drop: ((Element) throws(Panic) -> Void)?,
        _ scope: ThreadScope?
    ) throws(Panic) -> RustResult<(ThreadPacket<Element>, RustThread), IoError> {
        let named = try requestedName.map { (bytes: [UInt8]) throws(Panic) -> Str in
            try ThreadBuilder.validated(bytes)
        }
        let thread = RustThread(id: ThreadId.next(), named: named)
        let packet = ThreadPacket<Element>(dropValue: drop)
        scope?.started(packet)
        let state = ThreadState(thread)
        let start = ThreadStart {
            ThreadState.entered(state) {
                let ended: ThreadOutcome<Element>
                do throws(Panic) {
                    ended = .returned(try body())
                } catch let panic {
                    ended = .panicked(panic)
                }
                packet.store(ended)
                state.dropLocals(.threadExit)
            }
            packet.exited()
            scope?.ended()
        }
        let failure = ThreadStart.launch(start, ThreadBuilder.stackBytes(requestedStack))
        if failure != 0 {
            scope?.ended()
            return .err(IoError(code: failure))
        }
        return .ok((packet, thread))
    }

    /// The name as Rust's `Thread::new` takes it, which holds no NUL.
    static func validated(_ bytes: [UInt8]) throws(Panic) -> Str {
        if let position = bytes.firstIndex(of: 0) {
            let listed = bytes.map { (byte: UInt8) in Swift.String(byte) }.joined(separator: ", ")
            try Panics.raise(
                "thread name may not contain interior null bytes: NulError(\(position), [\(listed)])",
                at: StdLocations.current.library.threadNameNul)
        }
        return Str(bytes: bytes[...])
    }

    /// Rust's minimum stack of a spawned thread: `RUST_MIN_STACK`, or 2 MiB.
    private static let minimumStack: Swift.Int = {
        guard let text = getenv("RUST_MIN_STACK"),
            let parsed = Swift.Int(Swift.String(cString: text))
        else { return 2 * 1024 * 1024 }
        return parsed
    }()

    /// The least stack pthread starts a thread with on Apple's platforms.
    private static let pthreadMinimum = 16384

    /// The stack a thread is started with: what was asked, or Rust's minimum, at least what
    /// pthread takes, in whole pages.
    static func stackBytes(_ requested: Swift.UInt?) -> Swift.Int {
        let asked = requested.flatMap { (size: Swift.UInt) in Swift.Int(exactly: size) } ?? minimumStack
        let page = Swift.max(sysconf(Int32(_SC_PAGESIZE)), 1)
        let least = Swift.max(asked, pthreadMinimum)
        let (rounded, overflow) = least.addingReportingOverflow(page - 1)
        return overflow ? least : rounded - rounded % page
    }
}

/// What a thread the runtime starts runs, handed to it through pthread.
final class ThreadStart: @unchecked Sendable {
    // Shared across threads safely: Rust's closure is `Send`, and only the new thread calls it.
    let run: () -> Void

    init(_ run: @escaping () -> Void) {
        self.run = run
    }

    /// Starts a detached thread of `stack` bytes running `start`: one is joined through its
    /// packet. Gives pthread's error, or 0.
    static func launch(_ start: ThreadStart, _ stack: Swift.Int) -> Int32 {
        var attributes = pthread_attr_t()
        pthread_attr_init(&attributes)
        pthread_attr_setstacksize(&attributes, stack)
        pthread_attr_setdetachstate(&attributes, Int32(PTHREAD_CREATE_DETACHED))
        #if canImport(Darwin)
            var handle: pthread_t? = nil
        #else
            var handle = pthread_t()
        #endif
        // From here on the elements of a vector may be lent to two threads at once.
        SharedElements.threaded.store(true, ordering: .releasing)
        let context = Unmanaged.passRetained(start)
        let failure = pthread_create(
            &handle, &attributes, { (handed) in runStarted(handed) }, context.toOpaque())
        pthread_attr_destroy(&attributes)
        if failure != 0 { context.release() }
        return failure
    }
}

/// The entry of a thread the runtime starts: what it was handed, run once.
private func runStarted(_ context: UnsafeMutableRawPointer?) -> UnsafeMutableRawPointer? {
    guard let context else { return nil }
    Unmanaged<ThreadStart>.fromOpaque(context).takeRetainedValue().run()
    return nil
}
