/// Rust's `poison::Flag`: set where a guard, given while no panic unwound, drops as one unwinds.
struct PoisonFlag {
    var failed = false

    /// `Flag::done`, for a guard given while `panicking` said so.
    mutating func done(_ panicking: Swift.Bool) {
        if !panicking && Panics.panicking { failed = true }
    }
}

/// `sync::PoisonError<T>`: what a lock a panic poisoned gives, holding what it would have.
public struct PoisonError<T> {
    let guarded: T

    /// `PoisonError::new`.
    public init(_ guarded: T) {
        self.guarded = guarded
    }

    /// `PoisonError::into_inner`.
    public func intoInner() -> T { guarded }

    /// `PoisonError::get_ref`: a shared borrow of what it holds, which is what it holds.
    public func getRef() -> T { guarded }

    public enum Debug: DebugWitness {
        public typealias Value = PoisonError<T>

        public static func fmt(_ value: PoisonError<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("PoisonError")).finishNonExhaustive()
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = PoisonError<T>

        public static func fmt(_ value: PoisonError<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Str.Display.fmt(Str("poisoned lock: another task failed inside"), formatter)
        }
    }
}

/// `sync::TryLockError<T>`.
public enum TryLockError<T> {
    case poisoned(PoisonError<T>)
    case wouldBlock

    public var isPoisoned: Swift.Bool {
        if case .poisoned = self { return true }
        return false
    }

    public var isWouldBlock: Swift.Bool { !isPoisoned }

    /// What a `Poisoned` holds, which a pattern reads once it matched one, and writes through a
    /// `ref mut` binding.
    public var poisonedValue: PoisonError<T> {
        get {
            guard case .poisoned(let error) = self else {
                fatalError("rydshift: the value of a `Poisoned` read from a `WouldBlock`")
            }
            return error
        }
        set {
            guard case .poisoned = self else {
                fatalError("rydshift: the value of a `Poisoned` written to a `WouldBlock`")
            }
            self = .poisoned(newValue)
        }
    }

    /// Rust's writes the variant's name as a `str`'s `Debug` does.
    public enum Debug: DebugWitness {
        public typealias Value = TryLockError<T>

        public static func fmt(_ value: TryLockError<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .poisoned: return try Str.Debug.fmt(Str("Poisoned(..)"), formatter)
            case .wouldBlock: return try Str.Debug.fmt(Str("WouldBlock"), formatter)
            }
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryLockError<T>

        public static func fmt(_ value: TryLockError<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .poisoned:
                return try Str.Display.fmt(Str("poisoned lock: another task failed inside"), formatter)
            case .wouldBlock:
                return try Str.Display.fmt(Str("try_lock failed because the operation would block"), formatter)
            }
        }
    }
    /// `Error` of it, which has no source, but whose deprecated cause is the `PoisonError` it holds,
    /// laid out as `Laid` says.
    public enum Error<Laid: TypeLayoutKind>: ErrorWitness {
        public typealias Value = TryLockError<T>
        public typealias Bound0 = TryLockError<T>.Debug
        public typealias Bound1 = TryLockError<T>.Display

        public static func cause(_ value: TryLockError<T>) throws(Panic) -> DynError? {
            guard case .poisoned(let poisoned) = value else { return nil }
            return DynError.sourceless(
                { (formatter: Formatter) throws(Panic) -> FmtResult in try PoisonError<T>.Display.fmt(poisoned, formatter) },
                { (formatter: Formatter) throws(Panic) -> FmtResult in try PoisonError<T>.Debug.fmt(poisoned, formatter) },
                Laid.rust, .held(DynError.Held(Laid.id(), shared: poisoned)))
        }
    }
}

extension DebugStruct {
    /// The `data` field of a lock's `Debug`, written with `guarded` and `guarded` then dropped by
    /// `release`, as a panic of the field's unwinds too.
    func lockedField<T, Held: DebugWitness>(
        _ guarded: T, _ held: Held.Type, _ release: () -> Void
    ) throws(Panic) where Held.Value == T {
        try Panics.withCleanup(
            { () throws(Panic) in
                _ = try field(Str("data"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(guarded, formatter) })
            },
            { () throws(Panic) in release() })
    }
}

extension PoisonError {
    /// `PoisonError<T>` as generic code that holds what it holds otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (T) throws(Failure) -> Other) throws(Failure) -> PoisonError<Other> {
        PoisonError<Other>(try crossing(guarded))
    }
}

extension TryLockError {
    /// `TryLockError<T>` as generic code that holds what its poison holds otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (T) throws(Failure) -> Other) throws(Failure) -> TryLockError<Other> {
        switch self {
        case .poisoned(let error): .poisoned(try error.crossed(crossing))
        case .wouldBlock: .wouldBlock
        }
    }
}
