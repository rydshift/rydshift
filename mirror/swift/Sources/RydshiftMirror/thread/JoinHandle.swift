#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// How a thread ended: with what its closure gave, or with the panic that unwound out of it.
enum ThreadOutcome<T> {
    case returned(T)
    case panicked(Panic)
}

/// What a thread hands its join, as Rust's `Packet`: its outcome, held by the thread and by its
/// handle, and dropped by whichever of the two lets go of it last where nothing joined it.
final class ThreadPacket<T>: @unchecked Sendable {
    // Shared across threads safely: every field but `dropValue`, which never changes, is read
    // and written under `monitor`.
    let monitor = Monitor()
    var outcome: ThreadOutcome<T>?
    var finished = false
    /// The thread, and its handle until it is joined or dropped.
    var holders = 2
    /// The glue of what the closure gives, where it has any.
    let dropValue: ((T) throws(Panic) -> Void)?

    init(dropValue: ((T) throws(Panic) -> Void)?) {
        self.dropValue = dropValue
    }

    /// The thread's outcome, which the thread hands over as it ends.
    func finish(_ ended: ThreadOutcome<T>) {
        let last = monitor.locked { () -> Swift.Bool in
            outcome = ended
            finished = true
            holders -= 1
            monitor.notifyAll()
            return holders == 0
        }
        if last { dropOutcome() }
    }

    /// The outcome, once the thread has ended, which the handle no longer holds.
    func join() -> ThreadOutcome<T>? {
        monitor.locked { () -> ThreadOutcome<T>? in
            while !finished { monitor.wait() }
            holders -= 1
            let joined = outcome
            outcome = nil
            return joined
        }
    }

    /// The handle let go of without a join: the thread runs on, detached, and what it gives is
    /// dropped by whichever lets go of it last.
    func detach() {
        let last = monitor.locked { () -> Swift.Bool in
            holders -= 1
            return holders == 0
        }
        if last { dropOutcome() }
    }

    var isFinished: Swift.Bool {
        monitor.locked { finished }
    }

    /// Whether the thread panicked and nothing joined it, which a scope panics for.
    var unjoinedPanic: Swift.Bool {
        monitor.locked { () -> Swift.Bool in
            if case .panicked = outcome { return true }
            return false
        }
    }

    /// Drops the value the thread gave, where it has glue; a panic's payload has none. Rust
    /// aborts where that drop panics.
    private func dropOutcome() {
        guard let dropValue else { return }
        let dropped = monitor.locked { () -> T? in
            guard case .returned(let value) = outcome else { return nil }
            outcome = nil
            return value
        }
        guard let dropped else { return }
        do throws(Panic) {
            try dropValue(dropped)
        } catch {
            Io.writeStderr(Array("fatal runtime error: thread result panicked on drop, aborting\n".utf8))
            Io.abort()
        }
    }
}

/// `thread::JoinHandle<T>`: the thread, and what its join gives.
public struct JoinHandle<T> {
    let packet: ThreadPacket<T>
    /// `JoinHandle::thread`.
    public let thread: RustThread

    /// `JoinHandle::join`: waits for the thread to end, and gives what its closure gave, or the
    /// payload of the panic that ended it.
    @discardableResult
    public func join() -> RustResult<T, Box<DynAny>> {
        Threads.joined(packet.join())
    }

    /// `JoinHandle::is_finished`.
    public func isFinished() -> Swift.Bool {
        packet.isFinished
    }

    /// The drop of a handle of a thread whose value has glue.
    public func drop() {
        packet.detach()
    }
}

/// `thread::ScopedJoinHandle<T>`: a handle of a thread its scope joins, which is joined and let
/// go of as any other.
public typealias ScopedJoinHandle<T> = JoinHandle<T>

/// `thread::Scope`: the threads `thread::scope` waits for before it returns.
public final class ThreadScope: @unchecked Sendable {
    // Shared across threads safely: what it counts is read and written under `monitor`.
    let monitor = Monitor()
    var running = 0
    /// Whether each of its threads panicked with nothing to join it.
    var unjoined: [() -> Swift.Bool] = []

    init() {}

    /// `Scope::spawn`: a thread the scope joins, running `body`, whose value `drop` drops where
    /// it has glue.
    @discardableResult
    public func spawn<T>(
        _ body: @escaping () throws(Panic) -> T, drop: ((T) throws(Panic) -> Void)?
    ) throws(Panic) -> ScopedJoinHandle<T> {
        try ThreadBuilder.expected(ThreadBuilder().spawnedScoped(self, body, drop))
    }

    /// `spawn` of a closure that owns a value with glue, which the thread drops once it returns.
    @discardableResult
    public func spawn<T>(
        _ body: Owning<T>, drop: ((T) throws(Panic) -> Void)?
    ) throws(Panic) -> ScopedJoinHandle<T> {
        try ThreadBuilder.expected(ThreadBuilder().spawnedScoped(self, Threads.consumed(body), drop))
    }

    /// One more of its threads runs, whose packet says whether it panicked unjoined.
    func started<T>(_ packet: ThreadPacket<T>) {
        monitor.locked {
            running += 1
            unjoined.append { packet.unjoinedPanic }
        }
    }

    /// One of its threads has ended.
    func ended() {
        monitor.locked {
            running -= 1
            monitor.notifyAll()
        }
    }

    /// Waits for every thread it started, and says whether one panicked with nothing to join it.
    func joinAll() -> Swift.Bool {
        let checks = monitor.locked { () -> [() -> Swift.Bool] in
            while running != 0 { monitor.wait() }
            return unjoined
        }
        return checks.contains { (check: () -> Swift.Bool) in check() }
    }
}
