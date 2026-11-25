/// `core::ops::Bound`: an end of a range.
public enum Bound<T> {
    case Included(T)
    case Excluded(T)
    case Unbounded

    public var isIncluded: Swift.Bool {
        if case .Included = self { return true }
        return false
    }

    public var isExcluded: Swift.Bool {
        if case .Excluded = self { return true }
        return false
    }

    public var isUnbounded: Swift.Bool {
        if case .Unbounded = self { return true }
        return false
    }

    /// What an `Included` holds, which a pattern reads once it matched one.
    public var includedValue: T {
        get {
            guard case .Included(let value) = self else {
                fatalError("rydshift: the value of an `Included` read from another bound")
            }
            return value
        }
        set { self = .Included(newValue) }
    }

    /// What an `Excluded` holds, which a pattern reads once it matched one.
    public var excludedValue: T {
        get {
            guard case .Excluded(let value) = self else {
                fatalError("rydshift: the value of an `Excluded` read from another bound")
            }
            return value
        }
        set { self = .Excluded(newValue) }
    }

    /// `Bound::map`: an unbounded end stays one, and `mapper` is called on what another holds.
    public func map<U>(_ mapper: (T) throws(Panic) -> U) throws(Panic) -> Bound<U> {
        switch self {
        case .Unbounded: return .Unbounded
        case .Included(let value): return .Included(try mapper(value))
        case .Excluded(let value): return .Excluded(try mapper(value))
        }
    }

    /// The end in a place both sides of a call reach, made again around what it holds as the other
    /// side holds it, each object of the runtime's in it a view (`Placing.swift`).
    public func placed<U>(_ each: (T) -> U) -> Bound<U> {
        switch self {
        case .Unbounded: return .Unbounded
        case .Included(let value): return .Included(each(value))
        case .Excluded(let value): return .Excluded(each(value))
        }
    }

    /// `Bound<&T>::cloned`: a borrow of a value is the value, so the bound holds a clone of it.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> Bound<T>
    where Cloning.Value == T {
        try cloned(cloning, at: StdLocations.current.library.boundClonedValue)
    }

    private func cloned<Cloning: CloneWitness>(
        _ cloning: Cloning.Type, at location: Location
    ) throws(Panic) -> Bound<T> where Cloning.Value == T {
        try map { (value: T) throws(Panic) -> T in try Cloning.clone(value, at: location) }
    }
}

/// The impls `Bound` derives: `Clone`, `Copy`, `Debug`, `Hash`, `PartialEq` and `Eq`.
extension Bound {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Bound<T>

        public static func fmt(_ value: Bound<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Unbounded: return try formatter.writeStr(Str("Unbounded"))
            case .Included(let held): return try field(formatter, Str("Included"), held)
            case .Excluded(let held): return try field(formatter, Str("Excluded"), held)
            }
        }

        static func field(_ formatter: Formatter, _ name: Str, _ held: T) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, name,
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(held, inner) }])
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = Bound<T>

        public static func clone(_ value: Bound<T>, at location: Location) throws(Panic) -> Bound<T> {
            try value.cloned(Held.self, at: StdLocations.current.library.boundCloneValue)
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == T {
        public typealias Value = Bound<T>

        public static func copy(_ value: Bound<T>) -> Bound<T> {
            switch value {
            case .Included(let held): .Included(Held.copy(held))
            case .Excluded(let held): .Excluded(Held.copy(held))
            case .Unbounded: .Unbounded
            }
        }
    }

    /// The same variant, and what each holds equal by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T {
        public typealias Value = Bound<T>
        public typealias Other = Bound<Held.Other>

        public static func eq(_ value: Bound<T>, _ other: Bound<Held.Other>, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (.Included(let left), .Included(let right)), (.Excluded(let left), .Excluded(let right)):
                return try Held.eq(left, right, at: StdLocations.current.library.boundEqValue)
            case (.Unbounded, .Unbounded): return true
            case (.Included, _), (.Excluded, _), (.Unbounded, _): return false
            }
        }
    }

    /// The discriminant as an `isize`, then what the variant holds.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = Bound<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Bound<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value {
            case .Included(let held):
                try Hashing.writeIsize(state, 0)
                try Held.hash(held, state, hashing)
            case .Excluded(let held):
                try Hashing.writeIsize(state, 1)
                try Held.hash(held, state, hashing)
            case .Unbounded:
                try Hashing.writeIsize(state, 2)
            }
        }
    }
}
