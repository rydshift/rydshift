/// `cmp::Reverse`: a value that orders the other way, every comparison of two asked of the second
/// against the first, by the method Rust's impl asks.
public struct Reverse<T> {
    public var _0: T

    public init(_ value: T) {
        _0 = value
    }
}

extension Reverse {
    /// Derived: `Reverse(value)`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Reverse<T>

        public static func fmt(_ value: Reverse<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("Reverse"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(value._0, inner) }])
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = Reverse<T>

        public static func clone(_ value: Reverse<T>, at location: Location) throws(Panic) -> Reverse<T> {
            Reverse(try Held.clone(value._0, at: StdLocations.current.library.reverseCloneValue))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == T {
        public typealias Value = Reverse<T>

        public static func copy(_ value: Reverse<T>) -> Reverse<T> {
            Reverse(Held.copy(value._0))
        }
    }

    /// Derived: the values compared by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = Reverse<T>
        public typealias Other = Reverse<T>

        public static func eq(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value._0, other._0, at: StdLocations.current.library.reverseEqValue)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == T, Held.Other == T {
        public typealias Value = Reverse<T>
        public typealias Other = Reverse<T>

        public static func partialCmp(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                other._0, value._0, at: StdLocations.current.library.reversePartialCmpValue)
        }

        public static func lt(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(other._0, value._0, at: StdLocations.current.library.reverseLtValue)
        }

        public static func le(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(other._0, value._0, at: StdLocations.current.library.reverseLeValue)
        }

        public static func gt(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(other._0, value._0, at: StdLocations.current.library.reverseGtValue)
        }

        public static func ge(_ value: Reverse<T>, _ other: Reverse<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(other._0, value._0, at: StdLocations.current.library.reverseGeValue)
        }
    }

    /// `cmp` of the second against the first; `max`, `min` and `clamp` are Rust's defaults, by
    /// the reversed `PartialOrd`.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == T {
        public typealias Value = Reverse<T>
        public typealias Comparing = Reverse<T>.PartialOrd<Held.Comparing>

        public static func cmp(_ value: Reverse<T>, _ other: Reverse<T>) throws(Panic) -> Ordering {
            try Held.cmp(other._0, value._0)
        }
    }

    /// Derived: the value hashed.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = Reverse<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Reverse<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value._0, state, hashing)
        }
    }

    /// Derived: the value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = Reverse<T>

        public static func `default`() throws(Panic) -> Reverse<T> { Reverse(try Held.default()) }
    }
}
