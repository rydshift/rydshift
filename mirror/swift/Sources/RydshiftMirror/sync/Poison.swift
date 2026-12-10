/// Rust's `poison::Flag`: set where a guard, given while no panic unwound, drops as one unwinds.
struct PoisonFlag {
    var failed = false

    /// `Flag::done`, for a guard given while `panicking` said so.
    mutating func done(_ panicking: Swift.Bool) {
        if !panicking && Panics.panicking { failed = true }
    }
}

/// `sync::PoisonError<T>`: what a lock a panic poisoned gives, holding what it would have.
public struct PoisonError<Element> {
    let guarded: Element

    /// `PoisonError::new`.
    public init(_ guarded: Element) {
        self.guarded = guarded
    }

    /// `PoisonError::into_inner`.
    public func intoInner() -> Element { guarded }

    /// `PoisonError::get_ref`: a shared borrow of what it holds, which is what it holds.
    public func getRef() -> Element { guarded }

    public enum Debug: DebugWitness {
        public typealias Value = PoisonError<Element>

        public static func fmt(_ value: PoisonError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("PoisonError")).finishNonExhaustive()
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = PoisonError<Element>

        public static func fmt(_ value: PoisonError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Str.Display.fmt(Str("poisoned lock: another task failed inside"), formatter)
        }
    }
}

/// `sync::TryLockError<T>`.
public enum TryLockError<Element> {
    case poisoned(PoisonError<Element>)
    case wouldBlock

    public var isPoisoned: Swift.Bool {
        if case .poisoned = self { return true }
        return false
    }

    public var isWouldBlock: Swift.Bool { !isPoisoned }

    /// What a `Poisoned` holds, which a pattern reads once it matched one, and writes through a
    /// `ref mut` binding.
    public var poisonedValue: PoisonError<Element> {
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
        public typealias Value = TryLockError<Element>

        public static func fmt(_ value: TryLockError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .poisoned: return try Str.Debug.fmt(Str("Poisoned(..)"), formatter)
            case .wouldBlock: return try Str.Debug.fmt(Str("WouldBlock"), formatter)
            }
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryLockError<Element>

        public static func fmt(_ value: TryLockError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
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
        public typealias Value = TryLockError<Element>
        public typealias Bound0 = TryLockError<Element>.Debug
        public typealias Bound1 = TryLockError<Element>.Display

        public static func cause(_ value: TryLockError<Element>) throws(Panic) -> DynError? {
            guard case .poisoned(let poisoned) = value else { return nil }
            return DynError.sourceless(
                { (formatter: Formatter) throws(Panic) -> FmtResult in try PoisonError<Element>.Display.fmt(poisoned, formatter) },
                { (formatter: Formatter) throws(Panic) -> FmtResult in try PoisonError<Element>.Debug.fmt(poisoned, formatter) },
                Laid.rust, .held(DynError.Held(Laid.id(), shared: poisoned)))
        }
    }
}

extension DebugStruct {
    /// The `data` field of a lock's `Debug`, written with `guarded` and `guarded` then dropped by
    /// `release`, as a panic of the field's unwinds too.
    func lockedField<Element, Held: DebugWitness>(
        _ guarded: Element, _ held: Held.Type, _ release: () -> Void
    ) throws(Panic) where Held.Value == Element {
        try Panics.withCleanup(
            { () throws(Panic) in
                _ = try field(Str("data"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(guarded, formatter) })
            },
            { () throws(Panic) in release() })
    }
}

extension PoisonError {
    /// `PoisonError<T>` as generic code that holds what it holds otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (Element) throws(Failure) -> Other) throws(Failure) -> PoisonError<Other> {
        PoisonError<Other>(try crossing(guarded))
    }
}

extension TryLockError {
    /// `TryLockError<T>` as generic code that holds what its poison holds otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (Element) throws(Failure) -> Other) throws(Failure) -> TryLockError<Other> {
        switch self {
        case .poisoned(let error): .poisoned(try error.crossed(crossing))
        case .wouldBlock: .wouldBlock
        }
    }
}
