/// `cmp::Reverse`: a value that orders the other way, every comparison of two asked of the second
/// against the first, by the method Rust's impl asks.
public struct Reverse<Element> {
    public var _0: Element

    public init(_ value: Element) {
        _0 = value
    }
}

extension Reverse {
    /// Derived: `Reverse(value)`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>

        public static func fmt(_ value: Reverse<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("Reverse"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(value._0, inner) }])
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>

        public static func clone(_ value: Reverse<Element>, at location: Location) throws(Panic) -> Reverse<Element> {
            Reverse(try Held.clone(value._0, at: StdLocations.current.library.reverseCloneValue))
        }

        /// Rust's: what it holds cloned from what the source holds.
        public static func cloneFrom(_ value: inout Reverse<Element>, _ source: Reverse<Element>, at location: Location) throws(Panic) {
            try Held.cloneFrom(&value._0, source._0, at: StdLocations.current.library.reverseCloneFromValue)
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>

        public static func copy(_ value: Reverse<Element>) -> Reverse<Element> {
            Reverse(Held.copy(value._0))
        }
    }

    /// Derived: the values compared by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = Reverse<Element>
        public typealias Other = Reverse<Element>

        public static func eq(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value._0, other._0, at: StdLocations.current.library.reverseEqValue)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = Reverse<Element>
        public typealias Other = Reverse<Element>

        public static func partialCmp(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                other._0, value._0, at: StdLocations.current.library.reversePartialCmpValue)
        }

        public static func lt(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(other._0, value._0, at: StdLocations.current.library.reverseLtValue)
        }

        public static func le(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(other._0, value._0, at: StdLocations.current.library.reverseLeValue)
        }

        public static func gt(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(other._0, value._0, at: StdLocations.current.library.reverseGtValue)
        }

        public static func ge(_ value: Reverse<Element>, _ other: Reverse<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(other._0, value._0, at: StdLocations.current.library.reverseGeValue)
        }
    }

    /// `cmp` of the second against the first; `max`, `min` and `clamp` are Rust's defaults, by
    /// the reversed `PartialOrd`.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>
        public typealias Comparing = Reverse<Element>.PartialOrd<Held.Comparing>

        public static func cmp(_ value: Reverse<Element>, _ other: Reverse<Element>) throws(Panic) -> Ordering {
            try Held.cmp(other._0, value._0)
        }
    }

    /// Derived: the value hashed.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Reverse<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value._0, state, hashing)
        }
    }

    /// Derived: the value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Element {
        public typealias Value = Reverse<Element>

        public static func `default`() throws(Panic) -> Reverse<Element> { Reverse(try Held.default()) }
    }
}
