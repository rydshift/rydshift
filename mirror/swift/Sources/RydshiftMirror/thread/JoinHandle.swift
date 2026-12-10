#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// How a thread ended: with what its closure gave, or with the panic that unwound out of it.
enum ThreadOutcome<Element> {
    case returned(Element)
    case panicked(Panic)
}

/// What a thread hands its join, as Rust's `Packet`: its outcome, held by the thread and by its
/// handle, and dropped by whichever of the two lets go of it last where nothing joined it.
final class ThreadPacket<Element>: @unchecked Sendable {
    // Shared across threads safely: every field but `dropValue`, which never changes, is read
    // and written under `monitor`.
    let monitor = Monitor()
    var outcome: ThreadOutcome<Element>?
    var finished = false
    /// The thread, and its handle until it is joined or dropped.
    var holders = 2
    /// The glue of what the closure gives, where it has any.
    let dropValue: ((Element) throws(Panic) -> Void)?

    init(dropValue: ((Element) throws(Panic) -> Void)?) {
        self.dropValue = dropValue
    }

    /// The thread's outcome, which the thread hands over as its closure ends, before it drops its
    /// `thread_local!` values, as Rust's lets go of its packet.
    func store(_ ended: ThreadOutcome<Element>) {
        let last = monitor.locked { () -> Swift.Bool in
            outcome = ended
            holders -= 1
            return holders == 0
        }
        if last { dropOutcome() }
    }

    /// The thread has exited, its `thread_local!` values dropped, which a join waits for as
    /// Rust's joins the system's thread.
    func exited() {
        monitor.locked {
            finished = true
            monitor.notifyAll()
        }
    }

    /// The outcome, once the thread has ended, which the handle no longer holds.
    func join() -> ThreadOutcome<Element>? {
        monitor.locked { () -> ThreadOutcome<Element>? in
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

    /// Whether the thread has let go of its packet, as Rust's `is_finished` asks of the count of
    /// its `Arc`: only a handle asks, which still holds it.
    var isFinished: Swift.Bool {
        monitor.locked { holders == 1 }
    }

    /// Whether the thread panicked and nothing joined it, which a scope panics for.
    var unjoinedPanic: Swift.Bool {
        monitor.locked { () -> Swift.Bool in
            if case .panicked = outcome { return true }
            return false
        }
    }

    /// Drops what the thread gave where nothing joined it: its value, where it has glue, or its
    /// panic's payload, whose panic stays for its scope to read. Rust aborts where that drop panics.
    private func dropOutcome() {
        let left = monitor.locked { () -> ThreadOutcome<Element>? in
            let held = outcome
            if case .some(.returned) = held { outcome = nil }
            return held
        }
        do throws(Panic) {
            switch left {
            case .some(.returned(let value)):
                if let dropValue { try dropValue(value) }
            case .some(.panicked(let panic)):
                try panic.dropPayload()
            case .none:
                break
            }
        } catch {
            Io.writeStderr(Array("fatal runtime error: thread result panicked on drop, aborting\n".utf8))
            Io.abort()
        }
    }
}

/// `thread::JoinHandle<T>`: the thread, and what its join gives: its packet's outcome, or, for a
/// handle that crosses a call to generic code holding what the thread gives otherwise, the
/// caller's outcome crossed.
public struct JoinHandle<Element> {
    let joined: () -> ThreadOutcome<Element>?
    let finished: () -> Swift.Bool
    let detached: () -> Void
    /// `JoinHandle::thread`.
    public let thread: RustThread

    init(packet: ThreadPacket<Element>, thread: RustThread) {
        joined = packet.join
        finished = { packet.isFinished }
        detached = packet.detach
        self.thread = thread
    }

    init(
        joined: @escaping () -> ThreadOutcome<Element>?, finished: @escaping () -> Swift.Bool,
        detached: @escaping () -> Void, thread: RustThread
    ) {
        self.joined = joined
        self.finished = finished
        self.detached = detached
        self.thread = thread
    }

    /// `JoinHandle::join`: waits for the thread to end, and gives what its closure gave, or the
    /// payload of the panic that ended it.
    @discardableResult
    public func join() -> RustResult<Element, Box<DynAny>> {
        Threads.joined(joined())
    }

    /// `JoinHandle::is_finished`.
    public func isFinished() -> Swift.Bool {
        finished()
    }

    /// The drop of a handle of a thread whose value has glue.
    public func drop() {
        detached()
    }

    /// `JoinHandle<T>` as generic code that holds what the thread gives otherwise holds it: a
    /// handle of the same thread, whose join gives what this one's would, crossed by `toward`.
    /// Unjoined, the thread's value is dropped as this one's would be.
    public func crossed<Other>(_ toward: @escaping (Element) -> Other) -> JoinHandle<Other> {
        let joined = self.joined
        return JoinHandle<Other>(
            joined: { () -> ThreadOutcome<Other>? in
                switch joined() {
                case .some(.returned(let value)): .returned(toward(value))
                case .some(.panicked(let panic)): .panicked(panic)
                case .none: nil
                }
            },
            finished: finished, detached: detached, thread: thread)
    }
}

/// `thread::ScopedJoinHandle<T>`: a handle of a thread its scope joins, which is joined and let
/// go of as any other.
public typealias ScopedJoinHandle<Element> = JoinHandle<Element>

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
    public func spawn<Element>(
        _ body: @escaping () throws(Panic) -> Element, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> ScopedJoinHandle<Element> {
        try ThreadBuilder.expected(ThreadBuilder().spawnedScoped(self, body, drop))
    }

    /// `spawn` of a closure that owns a value with glue, which the thread drops once it returns.
    @discardableResult
    public func spawn<Element>(
        _ body: Owning<Element>, drop: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> ScopedJoinHandle<Element> {
        try ThreadBuilder.expected(ThreadBuilder().spawnedScoped(self, Threads.consumed(body), drop))
    }

    /// One more of its threads runs, whose packet says whether it panicked unjoined.
    func started<Element>(_ packet: ThreadPacket<Element>) {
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
