import Synchronization

/// `sync::Mutex<T>`: a lock its guard holds until it drops, which another thread waits for, and
/// Rust's poison flag.
final class MutexState {
    let monitor = Monitor()
    var holder: ThreadId?
    var poison = PoisonFlag()
}

public final class Mutex<Subject> {
    /// Where the value lies in the lock, where the program reads that: one past its offset.
    let laid = Atomic<Swift.UInt>(0)
    /// What it holds itself; none in one of an island's, until its value comes home.
    private var held: Subject?
    private let place: MutRef<Subject>?
    public internal(set) var value: Subject {
        get {
            if let place { return place.value }
            guard let held else { fatalError("rydshift: a lock of an island's was read before its value came home") }
            return held
        }
        set {
            if let place { place.value = newValue } else { held = newValue }
        }
    }
    /// The island its value is in while it is lent to one (`IslandSyncCells.swift`).
    let linking = IslandLinking<AnyObject>()
    /// What every thread that locks it waits on: who holds it, and its poison flag, under it.
    let state: MutexState
    var monitor: Monitor { state.monitor }
    var holder: ThreadId? {
        get { state.holder }
        set { state.holder = newValue }
    }
    var poison: PoisonFlag {
        get { state.poison }
        set { state.poison = newValue }
    }

    /// `Mutex::new`.
    public init(_ value: Subject) {
        self.held = value
        self.place = nil
        self.state = MutexState()
    }

    /// A lock of an island's, whose value is read from there, or one that moved holding `held`.
    init(unread held: Subject?) {
        self.held = held
        self.place = nil
        self.state = MutexState()
    }

    init(placed place: MutRef<Subject>, state: MutexState) {
        self.held = place.value
        self.place = place
        self.state = state
    }

    /// `Mutex::lock`: waits while another thread holds it. Rust's never returns where the
    /// calling thread holds it, and may panic, as this does.
    public func lock() throws(Panic) -> RustResult<MutexGuard<Subject>, PoisonError<MutexGuard<Subject>>> {
        let caller = Threads.current().id
        let held = monitor.locked { () -> Swift.Bool in
            if holder == caller { return true }
            while holder != nil { monitor.wait() }
            holder = caller
            return false
        }
        if held {
            fatalError("rydshift: re-entrant Mutex::lock would deadlock")
        }
        // The island's threads may hold it too, which it waits for there; a loan over is its own.
        _ = lockLink?.take(wait: true)
        return guarded()
    }

    /// `Mutex::try_lock`.
    public func tryLock() -> RustResult<MutexGuard<Subject>, TryLockError<MutexGuard<Subject>>> {
        let caller = Threads.current().id
        let taken = monitor.locked { () -> Swift.Bool in
            if holder != nil { return false }
            holder = caller
            return true
        }
        if !taken { return .err(.wouldBlock) }
        if lockLink?.take(wait: false) == false {
            monitor.locked {
                holder = nil
                monitor.notifyAll()
            }
            return .err(.wouldBlock)
        }
        switch guarded() {
        case .ok(let guarded): return .ok(guarded)
        case .err(let poisoned): return .err(.poisoned(poisoned))
        }
    }

    /// The guard of the lock the calling thread now holds.
    func guarded() -> RustResult<MutexGuard<Subject>, PoisonError<MutexGuard<Subject>>> {
        let guarded = MutexGuard(owner: self, panicking: Panics.panicking)
        return isPoisoned ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `Mutex::is_poisoned`.
    public var isPoisoned: Swift.Bool {
        if let poisoned = lockLink?.poisoned() { return poisoned }
        return monitor.locked { poison.failed }
    }

    /// `Mutex::clear_poison`.
    public func clearPoison() {
        if lockLink?.clearPoison() == true { return }
        monitor.locked { poison.failed = false }
    }

    /// Gives the lock up as `released` drops, poisoning it where a panic began to unwind since
    /// the guard was given.
    func unlock(_ released: MutexGuard<Subject>) {
        // The value goes back to the island, which poisons the lock there as it lets go.
        if let link = lockLink, link.put(poisons: !released.panicking && Panics.panicking) {
            monitor.locked {
                holder = nil
                monitor.notifyAll()
            }
            return
        }
        monitor.locked {
            poison.done(released.panicking)
            holder = nil
            monitor.notifyAll()
        }
    }

    /// Gives the lock up while a condition variable's waiter waits, the guard kept, its poison
    /// untouched.
    func unlockForWait() {
        monitor.locked {
            holder = nil
            monitor.notifyAll()
        }
    }

    /// Takes the lock again once a condition variable's waiter is woken.
    func relockAfterWait() {
        let caller = Threads.current().id
        monitor.locked {
            while holder != nil { monitor.wait() }
            holder = caller
        }
    }

    /// `Mutex::into_inner`.
    public func intoInner() -> RustResult<Subject, PoisonError<Subject>> {
        isPoisoned ? .err(PoisonError(value)) : .ok(value)
    }

    /// `Mutex::get_mut`.
    public func getMut() -> RustResult<MutRef<Subject>, PoisonError<MutRef<Subject>>> {
        let place = MutRef(get: { self.value }, set: { element in self.value = element })
        return isPoisoned ? .err(PoisonError(place)) : .ok(place)
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> RustResult<Subject, PoisonError<Subject>> {
        isPoisoned ? .err(PoisonError(value)) : .ok(value)
    }

    /// `Debug`: a struct of what it holds, taken with `try_lock`, or of `"<locked>"` while it is
    /// held, and whether it is poisoned.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = Mutex<Subject>

        public static func fmt(_ value: Mutex<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let builder = try DebugStruct(formatter, Str("Mutex"))
            switch value.tryLock() {
            case .ok(let guarded):
                try builder.lockedField(guarded.value, Held.self) { guarded.drop() }
            case .err(.poisoned(let poisoned)):
                try builder.lockedField(poisoned.guarded.value, Held.self) { poisoned.guarded.drop() }
            case .err(.wouldBlock):
                try builder.field(
                    Str("data"), DynDebug { (formatter: Formatter) throws(Panic) in try Str.Debug.fmt(Str("<locked>"), formatter) })
            }
            try builder.field(
                Str("poisoned"),
                DynDebug { (formatter: Formatter) throws(Panic) in try Boolean.Display.fmt(value.isPoisoned, formatter) })
            return try builder.finishNonExhaustive()
        }
    }

    /// `Default`: a lock of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = Mutex<Subject>

        public static func `default`() throws(Panic) -> Mutex<Subject> { Mutex(try Held.default()) }
    }
}

/// `sync::MutexGuard<T>`: the lock of a `Mutex`, which its drop gives back.
public struct MutexGuard<Element> {
    let owner: Mutex<Element>
    /// Whether a panic was unwinding when it was given: the guard of Rust's poison flag.
    let panicking: Swift.Bool

    /// What it guards, which `Deref` reads.
    public var value: Element { owner.value }

    /// The place it guards: `DerefMut`'s `&mut`.
    public var place: MutRef<Element> {
        let owner = owner
        return MutRef(get: { owner.value }, set: { element in owner.value = element }).placed(at: owner.valuePlace)
    }

    /// What it guards, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { place }

    /// The drop: the mutex poisoned where a panic began to unwind since it was given, and then
    /// unlocked.
    public func drop() {
        owner.unlock(self)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = MutexGuard<Element>

        public static func fmt(_ value: MutexGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = MutexGuard<Element>

        public static func fmt(_ value: MutexGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

extension Mutex {
    /// `mem::replace` of the mutex a `&mut` is, and an assignment through one: neither is locked,
    /// and each poison flag moves with its value.
    public func replace(with other: Mutex<Subject>) -> Mutex<Subject> {
        let old = Mutex(value)
        old.poison = poison
        value = other.value
        poison = other.poison
        return old
    }

    /// `mem::swap` of two mutexes, neither locked.
    public func swap(with other: Mutex<Subject>) {
        if self === other { return }
        Swift.swap(&value, &other.value)
        Swift.swap(&poison, &other.poison)
    }
}
