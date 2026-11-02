extension HashMap {
    /// Each entry in the order the map iterates, as `debug_map` writes them.
    public enum Debug<Key: DebugWitness, Valued: DebugWitness>: DebugWitness where Key.Value == K, Valued.Value == V {
        public typealias Value = HashMap<K, V, S>

        public static func fmt(_ value: HashMap<K, V, S>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let entries = value.entries.map { (entry: (key: K, value: V)) in (entry.key, entry.value) }
            return try DebugMap.entries(formatter, entries, Key.self, Valued.self)
        }
    }

    /// Equal where both hold as many entries and the other holds each key of this one with an
    /// equal value, which it finds by its own hash of the key.
    public enum PartialEq<Valued: PartialEqWitness>: PartialEqWitness where Valued.Value == V, Valued.Other == V {
        public typealias Value = HashMap<K, V, S>
        public typealias Other = HashMap<K, V, S>

        public static func eq(_ value: HashMap<K, V, S>, _ other: HashMap<K, V, S>, at location: Location) throws(Panic) -> Swift.Bool {
            if value.len != other.len { return false }
            for entry in value.entries {
                guard let held = try other.get(entry.key),
                    try Valued.eq(entry.value, held, at: StdLocations.current.collections.hashMapEqValue)
                else { return false }
            }
            return true
        }
    }

    /// The state cloned, then each entry, its key and then its value, in the order the map
    /// iterates, into the same buckets.
    public enum Clone<Key: CloneWitness, Valued: CloneWitness, State: CloneWitness>: CloneWitness
    where Key.Value == K, Valued.Value == V, State.Value == S {
        public typealias Value = HashMap<K, V, S>

        public static func clone(_ value: HashMap<K, V, S>, at location: Location) throws(Panic) -> HashMap<K, V, S> {
            let state = try State.clone(value.state, at: StdLocations.current.collections.hashMapCloneState)
            let table = try value.table.cloned { (entry: (key: K, value: V)) throws(Panic) in
                return (
                    try Key.clone(entry.key, at: StdLocations.current.collections.hashMapCloneEntry),
                    try Valued.clone(entry.value, at: StdLocations.current.collections.hashMapCloneEntry))
            }
            return HashMap(state, value.hashOf, value.keyEq, table)
        }
    }

    /// `HashMap::default`: an empty map of the state `Making` makes, as `with_hasher` makes one.
    public enum Default<
        Making: DefaultWitness, Hashing: HashWitness, Comparing: PartialEqWitness,
        Building: BuildHasherWitness, Group: TableGroupKind, Items: TableItemsKind
    >: DefaultWitness
    where
        Making.Value == S, Hashing.Value == K, Comparing.Value == K, Comparing.Other == K,
        Building.Value == S
    {
        public typealias Value = HashMap<K, V, S>

        public static func `default`() throws(Panic) -> HashMap<K, V, S> {
            try HashMap<K, V, S>.withHasher(
                try Making.default(), Hashing.self, Comparing.self, Building.self, Items.itemSize,
                Group.group)
        }
    }
}
