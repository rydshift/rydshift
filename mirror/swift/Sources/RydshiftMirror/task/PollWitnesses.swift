// `Poll`'s impls, as its derives write them: `Ready` the variant of discriminant zero and
// `Pending` of one, compared and hashed by them before what `Ready` holds.

extension Poll {
    /// The discriminant its derives read, an `isize`.
    var discriminant: Swift.Int {
        isReady ? 0 : 1
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = Poll<Element>

        public static func fmt(_ value: Poll<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .ready(let held):
                return try Formatter.debugTuple(
                    formatter, Str("Ready"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(held, inner) }])
            case .pending:
                return try formatter.writeStr(Str("Pending"))
            }
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = Poll<Element>

        public static func clone(_ value: Poll<Element>, at location: Location) throws(Panic) -> Poll<Element> {
            switch value {
            case .ready(let held):
                return .ready(try Held.clone(
                    held, at: StdLocations.current.library.pollCloneReady))
            case .pending: return .pending
            }
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = Poll<Element>

        public static func copy(_ value: Poll<Element>) -> Poll<Element> {
            switch value {
            case .ready(let held): .ready(Held.copy(held))
            case .pending: .pending
            }
        }
    }

    /// The discriminants equal, and then what both hold.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element {
        public typealias Value = Poll<Element>
        public typealias Other = Poll<Held.Other>

        public static func eq(_ value: Poll<Element>, _ other: Poll<Held.Other>, at location: Location) throws(Panic) -> Swift.Bool {
            guard value.discriminant == other.discriminant else { return false }
            guard case .ready(let held) = value, case .ready(let compared) = other else { return true }
            return try Held.eq(held, compared, at: StdLocations.current.library.pollEqReady)
        }
    }

    /// What both hold where both are `Ready`, and otherwise their discriminants.
    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Element {
        public typealias Value = Poll<Element>
        public typealias Other = Poll<Held.Other>

        public static func partialCmp(_ value: Poll<Element>, _ other: Poll<Held.Other>, at location: Location) throws(Panic) -> Ordering? {
            guard case .ready(let held) = value, case .ready(let compared) = other else {
                return Ordering.of(value.discriminant, other.discriminant)
            }
            return try Held.partialCmp(
                held, compared, at: StdLocations.current.library.pollPartialCmpReady)
        }
    }

    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Element {
        public typealias Value = Poll<Element>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Poll<Element>, _ other: Poll<Element>) throws(Panic) -> Ordering {
            guard case .ready(let held) = value, case .ready(let compared) = other else {
                return Ordering.of(value.discriminant, other.discriminant)
            }
            return try Held.cmp(held, compared)
        }
    }

    /// The discriminant, then what `Ready` holds.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = Poll<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Poll<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, value.discriminant)
            if case .ready(let held) = value { try Held.hash(held, state, hashing) }
        }
    }
}
