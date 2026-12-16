/// `BuildHasher` of `Value`: the hasher it makes, whose `Hasher` is `Hashing`.
public protocol BuildHasherWitness {
    associatedtype Value
    associatedtype Hashing: HasherWitness
    static func buildHasher(_ state: Value) throws(Panic) -> Hashing.Value
    /// `BuildHasher::hash_one`, which an impl may write itself and a map then hashes with: in
    /// the shape the witness of an impl's own takes, generic over the value and its `Hash`.
    static func hashOne<Hashed, HashedBy: HashWitness>(
        _ state: Value, _ value: Hashed, _ hashed: HashedBy.Type
    ) throws(Panic) -> UInt64 where HashedBy.Value == Hashed
}

extension BuildHasherWitness {
    /// Rust's `BuildHasher::hash_one`: `value` hashed by a hasher `state` makes, which is dropped
    /// once it is finished, and as a panic in hashing or finishing unwinds.
    public static func hashOne<Hashed, HashedBy: HashWitness>(
        _ state: Value, _ value: Hashed, _ hashed: HashedBy.Type
    ) throws(Panic) -> UInt64 where HashedBy.Value == Hashed {
        var hasher = try buildHasher(state)
        let place = MutRef<Hashing.Value>(get: { hasher }, set: { (written: Hashing.Value) in hasher = written })
        let hash: UInt64
        do throws(Panic) {
            try HashedBy.hash(value, place, Hashing.self)
            hash = try Hashing.finish(hasher)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try Hashing._dropValue(hasher) }
            throw panic
        }
        try Hashing._dropValue(hasher)
        return hash
    }
}

/// `RandomState`: the state of hashers whose hashes no program can rely on. Its keys are Rust's:
/// two words chosen at random once, the first stepped for each state made, so a map's keys hash
/// with SipHash-1-3 keyed as Rust's are, and a program's input cannot choose keys that collide.
public struct RandomState {
    let k0: UInt64
    let k1: UInt64

    /// The keys the next state takes, chosen once from the platform's randomness. A translated
    /// program has one thread, which these are the keys of.
    nonisolated(unsafe) static var keys: (UInt64, UInt64)? = nil

    /// `RandomState::new`: the keys, then the first stepped by one, as Rust's thread-local keys
    /// are.
    public init() {
        let (k0, k1) = RandomState.keys ?? (UInt64.random(in: .min ... .max), UInt64.random(in: .min ... .max))
        RandomState.keys = (k0 &+ 1, k1)
        self.k0 = k0
        self.k1 = k1
    }

    /// The state of the keys `k0` and `k1`, as an island hands one over.
    init(k0: UInt64, k1: UInt64) {
        self.k0 = k0
        self.k1 = k1
    }

    public enum BuildHasher: BuildHasherWitness {
        public typealias Value = RandomState
        public typealias Hashing = DefaultHasher.Hasher

        public static func buildHasher(_ state: RandomState) throws(Panic) -> DefaultHasher {
            DefaultHasher(k0: state.k0, k1: state.k1)
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = RandomState

        public static func `default`() throws(Panic) -> RandomState { RandomState() }
    }

    public enum Debug: DebugWitness {
        public typealias Value = RandomState

        public static func fmt(_ value: RandomState, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("RandomState { .. }"))
        }
    }

    /// A clone holds the same keys.
    public typealias Clone = Copied<RandomState>
}

/// `BuildHasherDefault<H>`, which makes each hasher with `H::default()` and holds nothing.
public struct BuildHasherDefault<Hasher> {
    public init() {}

    public enum BuildHasher<Hashing: HasherWitness, Making: DefaultWitness>: BuildHasherWitness
    where Hashing.Value == Hasher, Making.Value == Hasher {
        public typealias Value = BuildHasherDefault<Hasher>

        public static func buildHasher(_ state: BuildHasherDefault<Hasher>) throws(Panic) -> Hasher {
            try Making.default()
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = BuildHasherDefault<Hasher>

        public static func `default`() throws(Panic) -> BuildHasherDefault<Hasher> { BuildHasherDefault() }
    }

    public enum Debug: DebugWitness {
        public typealias Value = BuildHasherDefault<Hasher>

        public static func fmt(
            _ value: BuildHasherDefault<Hasher>, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("BuildHasherDefault"))
        }
    }

    public typealias Clone = Copied<BuildHasherDefault<Hasher>>
}
