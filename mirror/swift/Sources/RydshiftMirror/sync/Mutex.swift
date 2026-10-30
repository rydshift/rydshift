/// `sync::Mutex<T>`, in a program of one thread: a lock its guard holds until it drops, and
/// Rust's poison flag.
public final class Mutex<T> {
    public internal(set) var value: T
    var locked = false
    var poison = PoisonFlag()

    /// `Mutex::new`.
    public init(_ value: T) {
        self.value = value
    }

    /// `Mutex::lock`. Rust's never returns where the thread holds the lock, and may panic, as
    /// this does: a program of one thread that waits for it never ends.
    public func lock() throws(Panic) -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>> {
        if locked { try Panics.raise("rydshift: re-entrant Mutex::lock would deadlock") }
        return acquired()
    }

    /// `Mutex::try_lock`.
    public func tryLock() -> RustResult<MutexGuard<T>, TryLockError<MutexGuard<T>>> {
        if locked { return .err(.wouldBlock) }
        switch acquired() {
        case .ok(let guarded): return .ok(guarded)
        case .err(let poisoned): return .err(.poisoned(poisoned))
        }
    }

    func acquired() -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>> {
        locked = true
        let guarded = MutexGuard(owner: self, panicking: Panics.panicking)
        return poison.failed ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `Mutex::into_inner`.
    public func intoInner() -> RustResult<T, PoisonError<T>> {
        poison.failed ? .err(PoisonError(value)) : .ok(value)
    }

    /// `Mutex::get_mut`.
    public func getMut() -> RustResult<MutRef<T>, PoisonError<MutRef<T>>> {
        let place = MutRef(get: { self.value }, set: { self.value = $0 })
        return poison.failed ? .err(PoisonError(place)) : .ok(place)
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> RustResult<T, PoisonError<T>> {
        poison.failed ? .err(PoisonError(value)) : .ok(value)
    }

    /// `Debug`: a struct of what it holds, taken with `try_lock`, or of `"<locked>"` while it is
    /// held, and whether it is poisoned.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Mutex<T>

        public static func fmt(_ value: Mutex<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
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
                DynDebug { (formatter: Formatter) throws(Panic) in try Boolean.Display.fmt(value.poison.failed, formatter) })
            return try builder.finishNonExhaustive()
        }
    }

    /// `Default`: a lock of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = Mutex<T>

        public static func `default`() throws(Panic) -> Mutex<T> { Mutex(try Held.default()) }
    }
}

/// `sync::MutexGuard<T>`: the lock of a `Mutex`, which its drop gives back.
public struct MutexGuard<T> {
    let owner: Mutex<T>
    /// Whether a panic was unwinding when it was given: the guard of Rust's poison flag.
    let panicking: Swift.Bool

    /// What it guards, which `Deref` reads.
    public var value: T { owner.value }

    /// The place it guards: `DerefMut`'s `&mut`.
    public var place: MutRef<T> {
        let owner = owner
        return MutRef(get: { owner.value }, set: { owner.value = $0 })
    }

    /// The drop: the mutex poisoned where a panic began to unwind since it was given, and then
    /// unlocked.
    public func drop() {
        owner.poison.done(panicking)
        owner.locked = false
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = MutexGuard<T>

        public static func fmt(_ value: MutexGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = MutexGuard<T>

        public static func fmt(_ value: MutexGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}
