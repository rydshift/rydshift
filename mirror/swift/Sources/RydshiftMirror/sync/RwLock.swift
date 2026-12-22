import Synchronization

/// `sync::RwLock<T>`: shared reads or one write, each held by its guard until it drops, which
/// another thread waits for, and Rust's poison flag, which only a write guard sets.
final class RwLockState {
    let monitor = Monitor()
    var readers: [ThreadId: Swift.Int] = [:]
    var writer: ThreadId?
    var poison = PoisonFlag()
}

public final class RwLock<Subject> {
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
    /// What every thread that reads or writes it waits on: who reads it, who writes it, and its
    /// poison flag, under it.
    let state: RwLockState
    var monitor: Monitor { state.monitor }
    var readers: [ThreadId: Swift.Int] {
        get { state.readers }
        set { state.readers = newValue }
    }
    var writer: ThreadId? {
        get { state.writer }
        set { state.writer = newValue }
    }
    var poison: PoisonFlag {
        get { state.poison }
        set { state.poison = newValue }
    }

    /// `RwLock::new`.
    public init(_ value: Subject) {
        self.held = value
        self.place = nil
        self.state = RwLockState()
    }

    /// A lock of an island's, whose value is read from there, or one that moved holding `held`.
    init(unread held: Subject?) {
        self.held = held
        self.place = nil
        self.state = RwLockState()
    }

    init(placed place: MutRef<Subject>, state: RwLockState) {
        self.held = place.value
        self.place = place
        self.state = state
    }

    /// `RwLock::read`: waits while another thread writes. Rust's never returns while the calling
    /// thread writes, and may panic, as this does.
    public func read() throws(Panic) -> RustResult<RwLockReadGuard<Subject>, PoisonError<RwLockReadGuard<Subject>>> {
        let caller = Threads.current().id
        let held = monitor.locked { () -> Swift.Bool in
            if writer == caller { return true }
            while writer != nil { monitor.wait() }
            readers[caller, default: 0] += 1
            return false
        }
        if held {
            fatalError("rydshift: RwLock::read would deadlock")
        }
        _ = lockLink?.read(wait: true)
        return reading(caller)
    }

    /// `RwLock::try_read`.
    public func tryRead() -> RustResult<RwLockReadGuard<Subject>, TryLockError<RwLockReadGuard<Subject>>> {
        let caller = Threads.current().id
        let taken = monitor.locked { () -> Swift.Bool in
            if writer != nil { return false }
            readers[caller, default: 0] += 1
            return true
        }
        if !taken { return .err(.wouldBlock) }
        if lockLink?.read(wait: false) == false {
            monitor.locked {
                let left = (readers[caller] ?? 1) - 1
                readers[caller] = left == 0 ? nil : left
                monitor.notifyAll()
            }
            return .err(.wouldBlock)
        }
        switch reading(caller) {
        case .ok(let guarded): return .ok(guarded)
        case .err(let poisoned): return .err(.poisoned(poisoned))
        }
    }

    func reading(_ caller: ThreadId) -> RustResult<RwLockReadGuard<Subject>, PoisonError<RwLockReadGuard<Subject>>> {
        let guarded = RwLockReadGuard(owner: self, reader: caller)
        return isPoisoned ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `RwLock::write`: waits while another thread reads or writes, and, as `read`, panics
    /// where Rust's never returns.
    public func write() throws(Panic) -> RustResult<RwLockWriteGuard<Subject>, PoisonError<RwLockWriteGuard<Subject>>> {
        let caller = Threads.current().id
        let held = monitor.locked { () -> Swift.Bool in
            if writer == caller || readers[caller] != nil { return true }
            while writer != nil || !readers.isEmpty { monitor.wait() }
            writer = caller
            return false
        }
        if held {
            fatalError("rydshift: RwLock::write would deadlock")
        }
        _ = lockLink?.take(wait: true)
        let guarded = RwLockWriteGuard(owner: self, panicking: Panics.panicking)
        return isPoisoned ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `RwLock::try_write`.
    public func tryWrite() -> RustResult<RwLockWriteGuard<Subject>, TryLockError<RwLockWriteGuard<Subject>>> {
        let caller = Threads.current().id
        let taken = monitor.locked { () -> Swift.Bool in
            if writer != nil || !readers.isEmpty { return false }
            writer = caller
            return true
        }
        if !taken { return .err(.wouldBlock) }
        if lockLink?.take(wait: false) == false {
            monitor.locked {
                writer = nil
                monitor.notifyAll()
            }
            return .err(.wouldBlock)
        }
        let guarded = RwLockWriteGuard(owner: self, panicking: Panics.panicking)
        return isPoisoned ? .err(.poisoned(PoisonError(guarded))) : .ok(guarded)
    }

    /// `RwLock::is_poisoned`.
    public var isPoisoned: Swift.Bool {
        if let poisoned = lockLink?.poisoned() { return poisoned }
        return monitor.locked { poison.failed }
    }

    /// `RwLock::clear_poison`.
    public func clearPoison() {
        if lockLink?.clearPoison() == true { return }
        monitor.locked { poison.failed = false }
    }

    /// `RwLock::into_inner`.
    public func intoInner() -> RustResult<Subject, PoisonError<Subject>> {
        isPoisoned ? .err(PoisonError(value)) : .ok(value)
    }

    /// `RwLock::get_mut`.
    public func getMut() -> RustResult<MutRef<Subject>, PoisonError<MutRef<Subject>>> {
        let place = MutRef(get: { self.value }, set: { element in self.value = element })
        return isPoisoned ? .err(PoisonError(place)) : .ok(place)
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> RustResult<Subject, PoisonError<Subject>> {
        isPoisoned ? .err(PoisonError(value)) : .ok(value)
    }

    /// One read by `reader` given back.
    func endRead(_ reader: ThreadId) {
        monitor.locked {
            let left = (readers[reader] ?? 1) - 1
            readers[reader] = left == 0 ? nil : left
            monitor.notifyAll()
        }
        lockLink?.released()
    }

    /// The write given back as `released` drops, the lock poisoned where a panic began to unwind
    /// since the guard was given.
    func endWrite(_ released: RwLockWriteGuard<Subject>) {
        if let link = lockLink, link.put(poisons: !released.panicking && Panics.panicking) {
            monitor.locked {
                writer = nil
                monitor.notifyAll()
            }
            return
        }
        monitor.locked {
            poison.done(released.panicking)
            writer = nil
            monitor.notifyAll()
        }
    }

    /// `Debug`: a struct of what it holds, read with `try_read`, or of `<locked>` while it is
    /// written, and whether it is poisoned.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = RwLock<Subject>

        public static func fmt(_ value: RwLock<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let builder = try DebugStruct(formatter, Str("RwLock"))
            switch value.tryRead() {
            case .ok(let guarded):
                try builder.lockedField(guarded.value, Held.self) { guarded.drop() }
            case .err(.poisoned(let poisoned)):
                try builder.lockedField(poisoned.guarded.value, Held.self) { poisoned.guarded.drop() }
            case .err(.wouldBlock):
                try builder.field(
                    Str("data"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str("<locked>")) })
            }
            try builder.field(
                Str("poisoned"),
                DynDebug { (formatter: Formatter) throws(Panic) in try Boolean.Display.fmt(value.isPoisoned, formatter) })
            return try builder.finishNonExhaustive()
        }
    }

    /// `Default`: a lock of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = RwLock<Subject>

        public static func `default`() throws(Panic) -> RwLock<Subject> { RwLock(try Held.default()) }
    }
}

/// `sync::RwLockReadGuard<T>`: a shared read of an `RwLock`, which its drop gives back.
public struct RwLockReadGuard<Element> {
    let owner: RwLock<Element>
    /// The thread that reads, which is the one that drops it: a guard is not `Send`.
    let reader: ThreadId

    /// What it reads, which `Deref` reads.
    public var value: Element { owner.value }

    /// What it reads, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { RawPointers.fixed(owner.value, at: owner.valuePlace) }

    /// The drop: one reader fewer.
    public func drop() {
        owner.endRead(reader)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RwLockReadGuard<Element>

        public static func fmt(_ value: RwLockReadGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = RwLockReadGuard<Element>

        public static func fmt(_ value: RwLockReadGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

/// `sync::RwLockWriteGuard<T>`: the write of an `RwLock`, which its drop gives back.
public struct RwLockWriteGuard<Element> {
    let owner: RwLock<Element>
    /// Whether a panic was unwinding when it was given: the guard of Rust's poison flag.
    let panicking: Swift.Bool

    /// What it writes, which `Deref` reads.
    public var value: Element { owner.value }

    /// The place it writes: `DerefMut`'s `&mut`.
    public var place: MutRef<Element> {
        let owner = owner
        return MutRef(get: { owner.value }, set: { element in owner.value = element }).placed(at: owner.valuePlace)
    }

    /// What it guards, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { place }

    /// The drop: the lock poisoned where a panic began to unwind since it was given, and then no
    /// longer written.
    public func drop() {
        owner.endWrite(self)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RwLockWriteGuard<Element>

        public static func fmt(_ value: RwLockWriteGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = RwLockWriteGuard<Element>

        public static func fmt(_ value: RwLockWriteGuard<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

extension RwLock {
    /// `mem::replace` of the lock a `&mut` is, and an assignment through one: neither is held, and
    /// each poison flag moves with its value.
    public func replace(with other: RwLock<Subject>) -> RwLock<Subject> {
        let old = RwLock(value)
        old.poison = poison
        value = other.value
        poison = other.poison
        return old
    }

    /// `mem::swap` of two locks, neither held.
    public func swap(with other: RwLock<Subject>) {
        if self === other { return }
        Swift.swap(&value, &other.value)
        Swift.swap(&poison, &other.poison)
    }
}
