#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
    import RydshiftSystem
#endif
import Synchronization

/// `thread::ThreadId`: the number of a thread, one more than the last made. The main thread's is
/// the first, as Rust's runtime makes it before the program runs.
public struct ThreadId: Hashable, Sendable {
    let value: Swift.UInt64

    /// The last number given, which the main thread's is.
    private static let last = Atomic<Swift.UInt64>(1)

    static let main = ThreadId(value: 1)

    /// `ThreadId::new`: the next number.
    static func next() -> ThreadId {
        ThreadId(value: last.wrappingAdd(1, ordering: .relaxed).newValue)
    }

    public typealias Clone = Copied<ThreadId>
    public typealias Copy = Copied<ThreadId>
    public typealias PartialEq = Primitive<ThreadId>

    /// As its derive writes it: the number, a `u64`.
    public enum Hash: HashWitness {
        public typealias Value = ThreadId

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ThreadId, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU64(state, value.value)
        }
    }

    /// Rust's derive: `ThreadId(1)`.
    public enum Debug: DebugWitness {
        public typealias Value = ThreadId

        public static func fmt(_ value: ThreadId, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.debugTuple(Str("ThreadId"))
                .field(DynDebug { (inner: Formatter) throws(Panic) in
                    try Integer<Swift.UInt64>.Debug.fmt(value.value, inner)
                })
                .finish()
        }
    }
}

/// `thread::Thread`: a handle of a thread, its id and its name, which the thread parks on.
public final class RustThread: @unchecked Sendable {
    // Shared across threads safely: its id and name never change, and its parker is a monitor's.
    public let id: ThreadId
    let named: Str?
    let parker = Parker()

    init(id: ThreadId, named: Str?) {
        self.id = id
        self.named = named
    }

    /// `Thread::name`: the name it was built with, and `main` for the main thread.
    public var name: Str? {
        if let named { return named }
        return id == ThreadId.main ? Str("main") : nil
    }

    /// `Thread::unpark`: a thread parked on it goes on, and one that parks next does not wait.
    public func unpark() {
        parker.unpark()
    }

    /// A handle shares the thread, as Rust's `Thread` is an `Arc` of it.
    public typealias Clone = Copied<RustThread>

    /// `Thread { id: ThreadId(1), name: Some("main"), .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = RustThread

        public static func fmt(_ value: RustThread, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let name = value.name
            return try formatter.debugStruct(Str("Thread"))
                .field(
                    Str("id"),
                    DynDebug { (inner: Formatter) throws(Panic) in try ThreadId.Debug.fmt(value.id, inner) }
                )
                .field(
                    Str("name"),
                    DynDebug { (inner: Formatter) throws(Panic) in
                        guard let name else { return try inner.writeStr(Str("None")) }
                        return try inner.debugTuple(Str("Some"))
                            .field(DynDebug { (text: Formatter) throws(Panic) in try Str.Debug.fmt(name, text) })
                            .finish()
                    }
                )
                .finishNonExhaustive()
        }
    }
}

/// What a thread parks on: Rust's parker, a token `unpark` leaves and `park` takes, waiting
/// while there is none.
final class Parker: @unchecked Sendable {
    // Shared across threads safely: the token is read and written under the monitor.
    private let monitor = Monitor()
    private var token = false

    func park() {
        monitor.locked {
            while !token { monitor.wait() }
            token = false
        }
    }

    /// `park`, for no longer than `duration`, as `park_timeout` waits.
    func park(for duration: RustDuration) {
        monitor.locked {
            if !token {
                let (seconds, nanoseconds) = Threads.waited(duration)
                _ = monitor.wait(seconds: seconds, nanoseconds: nanoseconds)
            }
            token = false
        }
    }

    func unpark() {
        monitor.locked {
            token = true
            monitor.notifyAll()
        }
    }
}

/// Where a thread drops its `thread_local!` values: as it exits, or as the process ends, after
/// Rust's cleanup has written out standard output, which is unbuffered from then on.
enum LocalsDropped {
    case threadExit
    case processExit
}

/// What the runtime keeps of each thread: its handle, its `thread_local!` values and the
/// destructors of those with glue, and whether it runs the panic hook.
final class ThreadState: @unchecked Sendable {
    // Shared across threads safely: only its own thread reads or writes `locals`, `destructors`
    // and `inHook`, and the handle never changes.
    let thread: RustThread
    var locals: [ObjectIdentifier: AnyObject] = [:]
    /// The destructor of each value with glue it has made, in the order it made them.
    private var destructors: [() throws(Panic) -> Void] = []
    var inHook = false
    /// The layouts each call the thread is in hands the program's methods the code it calls
    /// reaches (`LayoutFrames`), innermost last.
    var layoutFrames: [[Swift.String: [TabledLayout?]]] = []
    /// The keys of the crates whose island support knows what this thread is called.
    var namedIslands: Set<String> = []
    /// The text each call into an island the thread is in lent, innermost last.
    var lentTexts: [IslandLentTexts] = []
    /// The program's errors each call into an island the thread is in lent, innermost last.
    var lentErrors: [[UInt64: DynError]] = []
    /// How deep the thread is in calls into an island, which a panic raised formatting an error
    /// the island holds goes on from once it returns.
    var callingIsland = 0
    /// The first such panic of the call into the island the thread is in.
    var hostPanic: Panic? = nil
    /// The text of the last error of the program's the island had formatted on this thread.
    var errorText: [UInt8] = []
    /// What the program answered the island's last call of one of its methods on this thread.
    var proxyAnswer: [UInt8] = []
    /// What the last call left of each value the island lent it to change.
    var proxyLeft: [UInt8] = []
    /// The cells each crate's island reaches on this thread, by the crate's key.
    var islandCells: [String: IslandCells] = [:]
    /// Where the program called each `#[track_caller]` island function whose call is running.
    var trackedSites: [Location] = []

    init(_ thread: RustThread) {
        self.thread = thread
    }

    /// The main thread's, which the process's main thread is.
    static let main = ThreadState(RustThread(id: ThreadId.main, named: nil))

    /// Takes the destructor of a value with glue it made, as Rust's registers it where it first
    /// makes the value.
    func register(_ destructor: @escaping () throws(Panic) -> Void) {
        _ = ThreadState.droppedAtExit
        destructors.append(destructor)
    }

    /// The thread that ends the process drops its values once standard output is written out,
    /// as the C library's `exit` drops them, whatever ends it: `main`'s end, `process::exit`, or
    /// the platform. What they print is written out after them.
    private static let droppedAtExit: Void = {
        _ = atexit {
            ThreadState.current.dropLocals(.processExit)
            Io.flushStdout()
        }
    }()

    /// Drops its `thread_local!` values, the last made first, until none is left: one a
    /// destructor makes is dropped in turn, as Rust's thread does as it exits. Rust aborts where
    /// one panics, and as the process ends what was printed is written out before it aborts.
    func dropLocals(_ dropped: LocalsDropped) {
        while let destructor = destructors.popLast() {
            do throws(Panic) {
                try destructor()
            } catch {
                switch dropped {
                case .threadExit: break
                case .processExit: Io.flushStdout()
                }
                Io.writeStderr(Array("fatal runtime error: thread local panicked on drop, aborting\n".utf8))
                Io.abort()
            }
        }
    }

    /// Where each thread finds its own: what a thread the runtime started is handed as it starts,
    /// and what any other makes the first time it asks, which it drops its values from as it
    /// exits.
    static let key: pthread_key_t = {
        var key = pthread_key_t()
        pthread_key_create(&key) { (held) in ThreadState.exiting(held) }
        return key
    }()

    /// A thread the runtime did not start exits, holding `held`: its values are dropped while
    /// it is still the thread's, as Rust drops them as any thread exits.
    private static func exiting(_ held: UnsafeMutableRawPointer?) {
        guard let held else { return }
        pthread_setspecific(key, held)
        let state = Unmanaged<ThreadState>.fromOpaque(held)
        state.takeUnretainedValue().dropLocals(.threadExit)
        pthread_setspecific(key, nil)
        state.release()
    }

    /// The calling thread's. One the runtime did not start is a thread of no name with an id of
    /// its own, which it keeps for as long as it runs, as Rust gives one.
    static var current: ThreadState {
        if let held = pthread_getspecific(key) {
            return Unmanaged<ThreadState>.fromOpaque(held).takeUnretainedValue()
        }
        #if canImport(Darwin)
            let isMain = pthread_main_np() != 0
        #else
            let isMain = rydshift_is_main_thread() != 0
        #endif
        let state = isMain ? main : ThreadState(RustThread(id: ThreadId.next(), named: nil))
        pthread_setspecific(key, Unmanaged.passRetained(state).toOpaque())
        return state
    }

    /// Makes `state` the calling thread's while `body` runs, as a thread the runtime starts is.
    static func entered(_ state: ThreadState, _ body: () -> Void) {
        let held = Unmanaged.passRetained(state)
        pthread_setspecific(key, held.toOpaque())
        body()
        pthread_setspecific(key, nil)
        held.release()
    }
}
