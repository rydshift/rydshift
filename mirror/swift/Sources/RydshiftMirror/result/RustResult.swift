/// `Result<T, E>`. Swift's own asks its error to be an `Error`, which Rust's need not be.
public enum RustResult<Element, FailureType> {
    case ok(Element)
    case err(FailureType)

    /// Whether it is `Ok`, as a pattern of it asks.
    public var isOk: Bool {
        if case .ok = self { return true }
        return false
    }

    /// What `Ok` holds, which a pattern reads, and a mutable binding of it writes, once it has
    /// seen the value is `Ok`.
    public var okValue: Element {
        get {
            guard case .ok(let value) = self else {
                fatalError("rydshift: the value of an `Ok` read from an `Err`")
            }
            return value
        }
        set {
            self = .ok(newValue)
        }
    }

    /// What `Err` holds, which a pattern reads, and a mutable binding of it writes, once it has
    /// seen the value is `Err`.
    public var errValue: FailureType {
        get {
            guard case .err(let error) = self else {
                fatalError("rydshift: the error of an `Err` read from an `Ok`")
            }
            return error
        }
        set {
            self = .err(newValue)
        }
    }
}

extension RustResult {
    /// A `ControlFlow` this result holds: `Continue` or `Break` and what it holds, as a tuple
    /// struct, its first case `Continue` as the type's first variant.
    public enum ControlFlowDebug<Held: DebugWitness, Failure: DebugWitness>: DebugWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>

        public static func fmt(_ value: RustResult<Element, FailureType>, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value {
            case .ok(let held):
                return try Formatter.debugTuple(
                    formatter, Str("Continue"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(held, inner) }])
            case .err(let failure):
                return try Formatter.debugTuple(
                    formatter, Str("Break"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try Failure.fmt(failure, inner) }])
            }
        }
    }

    /// `Ok` or `Err` and what it holds, as a tuple struct.
    public enum Debug<Held: DebugWitness, Failure: DebugWitness>: DebugWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>

        public static func fmt(_ value: RustResult<Element, FailureType>, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            switch value {
            case .ok(let held):
                return try Formatter.debugTuple(
                    formatter, Str("Ok"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(held, inner) }])
            case .err(let failure):
                return try Formatter.debugTuple(
                    formatter, Str("Err"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try Failure.fmt(failure, inner) }])
            }
        }
    }

    /// Its `clone_from` Rust's: a payload cloned from the other's of the same variant, or the
    /// clone written over the place and what it held dropped.
    public enum Clone<Held: CloneWitness, Failure: CloneWitness>: ClonesFromDropping
    where Held.Value == Element, Failure.Value == FailureType {
        public static func cloneFrom(
            _ value: inout RustResult<Element, FailureType>, _ source: RustResult<Element, FailureType>,
            at location: Location
        ) throws(Panic) {
            try cloneFrom(&value, source, dropping: nil, at: location)
        }

        public static func cloneFrom(
            _ value: inout RustResult<Element, FailureType>, _ source: RustResult<Element, FailureType>,
            dropping: ((RustResult<Element, FailureType>) throws(Panic) -> Void)?, at location: Location
        ) throws(Panic) {
            switch (value, source) {
            case (.ok(var held), .ok(let from)):
                defer { value = .ok(held) }
                try Held.cloneFrom(&held, from, at: StdLocations.current.library.resultCloneFromOk)
            case (.err(var failure), .err(let from)):
                defer { value = .err(failure) }
                try Failure.cloneFrom(&failure, from, at: StdLocations.current.library.resultCloneFromErr)
            case (.ok, .err), (.err, .ok):
                let made = try clone(source, at: location)
                let replaced = value
                value = made
                try dropping?(replaced)
            }
        }

        public typealias Value = RustResult<Element, FailureType>

        public static func clone(_ value: RustResult<Element, FailureType>, at location: Location) throws(Panic) -> RustResult<Element, FailureType> {
            switch value {
            case .ok(let held):
                return .ok(try Held.clone(
                    held, at: StdLocations.current.library.resultCloneOk))
            case .err(let failure):
                return .err(try Failure.clone(
                    failure, at: StdLocations.current.library.resultCloneErr))
            }
        }
    }

    public enum Copy<Held: CopyWitness, Failure: CopyWitness>: CopyWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>

        public static func copy(_ value: RustResult<Element, FailureType>) -> RustResult<Element, FailureType> {
            switch value {
            case .ok(let held): .ok(Held.copy(held))
            case .err(let failure): .err(Failure.copy(failure))
            }
        }
    }

    /// Equal where both are `Ok` of equal values, or both `Err` of equal errors.
    public enum PartialEq<Held: PartialEqWitness, Failure: PartialEqWitness>: PartialEqWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>
        public typealias Other = RustResult<Held.Other, Failure.Other>

        public static func eq(_ value: RustResult<Element, FailureType>, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (.ok(let left), .ok(let right)):
                return try Held.eq(left, right, at: StdLocations.current.library.resultEqOk)
            case (.err(let left), .err(let right)):
                return try Failure.eq(left, right, at: StdLocations.current.library.resultEqErr)
            case (.ok, .err), (.err, .ok): return false
            }
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness, Failure: PartialOrdWitness>: PartialOrdWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>
        public typealias Other = RustResult<Held.Other, Failure.Other>

        public static func partialCmp(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Ordering? {
            switch (value, other) {
            case (.ok(let left), .ok(let right)):
                return try Held.partialCmp(
                    left, right, at: StdLocations.current.library.resultPartialCmpOk)
            case (.err(let left), .err(let right)):
                return try Failure.partialCmp(
                    left, right, at: StdLocations.current.library.resultPartialCmpErr)
            case (.ok, .err): return .Less
            case (.err, .ok): return .Greater
            }
        }
    }

    public enum Ord<Held: OrdWitness, Failure: OrdWitness>: OrdWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>
        public typealias Comparing = PartialOrd<Held.Comparing, Failure.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            switch (value, other) {
            case (.ok(let left), .ok(let right)): return try Held.cmp(left, right)
            case (.err(let left), .err(let right)): return try Failure.cmp(left, right)
            case (.ok, .err): return .Less
            case (.err, .ok): return .Greater
            }
        }
    }
}

extension RustResult {
    /// `Result::transpose`: `Ok(Some(x))` is `Some(Ok(x))`, `Ok(None)` is `None`, and `Err(e)` is
    /// `Some(Err(e))`.
    public func transpose<Held>() -> RustResult<Held, FailureType>? where Element == Held? {
        switch self {
        case .ok(let held?): .ok(held)
        case .ok(nil): nil
        case .err(let failure): .err(failure)
        }
    }
}

extension RustResult: Equatable where Element: Equatable, FailureType: Equatable {}
