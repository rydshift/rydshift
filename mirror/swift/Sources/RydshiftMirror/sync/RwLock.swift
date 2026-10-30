/// `sync::RwLock<T>`, in a program of one thread: shared reads or one write, each held by its
/// guard until it drops, and Rust's poison flag, which only a write guard sets.
public final class RwLock<T> {
    public internal(set) var value: T
    var readers = 0
    var writing = false
    var poison = PoisonFlag()

    /// `RwLock::new`.
    public init(_ value: T) {
        self.value = value
    }

    /// `RwLock::read`. Rust's never returns while the thread writes, and may panic, as this does:
    /// a program of one thread that waits for the write to end never ends.
    public func read() throws(Panic) -> RustResult<RwLockReadGuard<T>, PoisonError<RwLockReadGuard<T>>> {
        if writing { try Panics.raise("rydshift: RwLock::read would deadlock") }
        return reading()
    }

    /// `RwLock::try_read`.
    func tryRead() -> RustResult<RwLockReadGuard<T>, TryLockError<RwLockReadGuard<T>>> {
        if writing { return .err(.wouldBlock) }
        switch reading() {
        case .ok(let guarded): return .ok(guarded)
        case .err(let poisoned): return .err(.poisoned(poisoned))
        }
    }

    func reading() -> RustResult<RwLockReadGuard<T>, PoisonError<RwLockReadGuard<T>>> {
        readers += 1
        let guarded = RwLockReadGuard(owner: self)
        return poison.failed ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `RwLock::write`, which, as `read`, panics where Rust's never returns.
    public func write() throws(Panic) -> RustResult<RwLockWriteGuard<T>, PoisonError<RwLockWriteGuard<T>>> {
        if writing || readers != 0 { try Panics.raise("rydshift: RwLock::write would deadlock") }
        writing = true
        let guarded = RwLockWriteGuard(owner: self, panicking: Panics.panicking)
        return poison.failed ? .err(PoisonError(guarded)) : .ok(guarded)
    }

    /// `Debug`: a struct of what it holds, read with `try_read`, or of `<locked>` while it is
    /// written, and whether it is poisoned.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RwLock<T>

        public static func fmt(_ value: RwLock<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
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
                DynDebug { (formatter: Formatter) throws(Panic) in try Boolean.Display.fmt(value.poison.failed, formatter) })
            return try builder.finishNonExhaustive()
        }
    }

    /// `Default`: a lock of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = RwLock<T>

        public static func `default`() throws(Panic) -> RwLock<T> { RwLock(try Held.default()) }
    }
}

/// `sync::RwLockReadGuard<T>`: a shared read of an `RwLock`, which its drop gives back.
public struct RwLockReadGuard<T> {
    let owner: RwLock<T>

    /// What it reads, which `Deref` reads.
    public var value: T { owner.value }

    /// The drop: one reader fewer.
    public func drop() {
        owner.readers -= 1
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RwLockReadGuard<T>

        public static func fmt(_ value: RwLockReadGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = RwLockReadGuard<T>

        public static func fmt(_ value: RwLockReadGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

/// `sync::RwLockWriteGuard<T>`: the write of an `RwLock`, which its drop gives back.
public struct RwLockWriteGuard<T> {
    let owner: RwLock<T>
    /// Whether a panic was unwinding when it was given: the guard of Rust's poison flag.
    let panicking: Swift.Bool

    /// What it writes, which `Deref` reads.
    public var value: T { owner.value }

    /// The place it writes: `DerefMut`'s `&mut`.
    public var place: MutRef<T> {
        let owner = owner
        return MutRef(get: { owner.value }, set: { owner.value = $0 })
    }

    /// The drop: the lock poisoned where a panic began to unwind since it was given, and then no
    /// longer written.
    public func drop() {
        owner.poison.done(panicking)
        owner.writing = false
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RwLockWriteGuard<T>

        public static func fmt(_ value: RwLockWriteGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = RwLockWriteGuard<T>

        public static func fmt(_ value: RwLockWriteGuard<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}
