/// `BuildHasher` of `Value`: the hasher it makes, whose `Hasher` is `Hashing`.
public protocol BuildHasherWitness {
    associatedtype Value
    associatedtype Hashing: HasherWitness
    static func buildHasher(_ state: Value) throws(Panic) -> Hashing.Value
}

extension BuildHasherWitness {
    /// `BuildHasher::hash_one`: `value` hashed by a hasher `state` makes.
    public static func hashOne<Hashed: HashWitness>(
        _ state: Value, _ value: Hashed.Value, _ hashed: Hashed.Type
    ) throws(Panic) -> UInt64 {
        var hasher = try buildHasher(state)
        let place = MutRef<Hashing.Value>(get: { hasher }, set: { (written: Hashing.Value) in hasher = written })
        try Hashed.hash(value, place, Hashing.self)
        return try Hashing.finish(hasher)
    }
}

/// `RandomState`: the state of hashers whose hashes no program can rely on, so a map of it
/// hashes with the runtime's own hasher, which spreads keys and is cheap.
public struct RandomState {
    public init() {}

    public enum BuildHasher: BuildHasherWitness {
        public typealias Value = RandomState
        public typealias Hashing = KeyHasher.Hasher

        public static func buildHasher(_ state: RandomState) throws(Panic) -> KeyHasher { KeyHasher() }
    }

    public enum Default: DefaultWitness {
        public typealias Value = RandomState

        public static func `default`() throws(Panic) -> RandomState { RandomState() }
    }

    public typealias Clone = Copied<RandomState>
}

/// The hasher of `RandomState`'s maps: a word at a time, each mixed in by a rotation and a
/// multiplication, as rustc's `FxHasher` does. A program sees only what its own `Hash` writes.
public struct KeyHasher {
    var hash: UInt64 = 0

    mutating func add(_ word: UInt64) {
        hash = (hash << 5 | hash >> 59 ^ word) &* 0x517c_c1b7_2722_0a95
    }

    public enum Hasher: HasherWitness {
        public typealias Value = KeyHasher

        public static func write(_ hasher: MutRef<KeyHasher>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            var state = hasher.value
            var word: UInt64 = 0
            var shift: UInt64 = 0
            for byte in bytes {
                word |= UInt64(byte) << shift
                shift += 8
                if shift == 64 {
                    state.add(word)
                    word = 0
                    shift = 0
                }
            }
            if shift > 0 { state.add(word) }
            hasher.value = state
        }

        public static func finish(_ hasher: KeyHasher) throws(Panic) -> UInt64 { hasher.hash }

        static func added(_ hasher: MutRef<KeyHasher>, _ word: UInt64) {
            var state = hasher.value
            state.add(word)
            hasher.value = state
        }

        public static func writeU8(_ hasher: MutRef<KeyHasher>, _ value: UInt8) throws(Panic) {
            added(hasher, UInt64(value))
        }

        public static func writeU16(_ hasher: MutRef<KeyHasher>, _ value: UInt16) throws(Panic) {
            added(hasher, UInt64(value))
        }

        public static func writeU32(_ hasher: MutRef<KeyHasher>, _ value: UInt32) throws(Panic) {
            added(hasher, UInt64(value))
        }

        public static func writeU64(_ hasher: MutRef<KeyHasher>, _ value: UInt64) throws(Panic) {
            added(hasher, value)
        }

        public static func writeU128(_ hasher: MutRef<KeyHasher>, _ value: UInt128) throws(Panic) {
            added(hasher, UInt64(truncatingIfNeeded: value))
            added(hasher, UInt64(truncatingIfNeeded: value >> 64))
        }

        public static func writeUsize(_ hasher: MutRef<KeyHasher>, _ value: Swift.UInt) throws(Panic) {
            added(hasher, UInt64(value))
        }
    }
}

/// `BuildHasherDefault<H>`, which makes each hasher with `H::default()` and holds nothing.
public struct BuildHasherDefault<H> {
    public init() {}

    public enum BuildHasher<Hashing: HasherWitness, Making: DefaultWitness>: BuildHasherWitness
    where Hashing.Value == H, Making.Value == H {
        public typealias Value = BuildHasherDefault<H>

        public static func buildHasher(_ state: BuildHasherDefault<H>) throws(Panic) -> H {
            try Making.default()
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = BuildHasherDefault<H>

        public static func `default`() throws(Panic) -> BuildHasherDefault<H> { BuildHasherDefault() }
    }

    public typealias Clone = Copied<BuildHasherDefault<H>>
}
