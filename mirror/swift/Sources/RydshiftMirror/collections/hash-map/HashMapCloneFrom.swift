// A hash map's and a hash set's `clone_from`, hashbrown's.

extension HashMap {
    /// The entries dropped first, a drop that panics leaving the rest undropped and the map
    /// empty; then each of the source's cloned into the same buckets, a clone that panics
    /// dropping those made; then the state cloned from the source's.
    func clonedFrom<Key: CloneWitness, Valued: CloneWitness, State: CloneWitness>(
        _ source: HashMap<MapKey, Payload, Hasher>, _ key: Key.Type, _ valued: Valued.Type,
        _ state: State.Type, _ drops: EntryDrops<MapKey, Payload>
    ) throws(Panic) where Key.Value == MapKey, Valued.Value == Payload, State.Value == Hasher {
        defer { wrote() }
        try clear(drops)
        var made: [(key: MapKey, value: Payload)] = []
        // A function, whose throwing is declared, where a closure's is inferred from its body.
        func cloneEntry(_ entry: (key: MapKey, value: Payload)) throws(Panic) -> (key: MapKey, value: Payload) {
            let key = try Key.clone(entry.key, at: StdLocations.current.collections.hashMapCloneEntry)
            let value: Payload
            do {
                value = try Valued.clone(entry.value, at: StdLocations.current.collections.hashMapCloneEntry)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try drops.dropKey(key) }
                throw panic
            }
            made.append((key, value))
            return (key, value)
        }
        let cloned: RawTable<(key: MapKey, value: Payload)>
        do {
            cloned = try source.table.cloned(cloneEntry)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                for entry in made { try drops.dropPair(entry.key, entry.value) }
            }
            throw panic
        }
        table.adopt(cloned)
        hashOf = source.hashOf
        keyEq = source.keyEq
        try State.cloneFrom(&self.state, source.state, at: StdLocations.current.collections.hashMapCloneFromState)
    }

    /// `Clone` of a map whose keys or values have glue, which its `clone_from` drops.
    public enum CloneDropping<
        Key: CloneWitness, Valued: CloneWitness, State: CloneWitness, KeyGlue: DropGlue, ValueGlue: DropGlue
    >: CloneWitness
    where
        Key.Value == MapKey, Valued.Value == Payload, State.Value == Hasher, KeyGlue.Value == MapKey,
        ValueGlue.Value == Payload
    {
        public typealias Value = HashMap<MapKey, Payload, Hasher>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try Clone<Key, Valued, State>.clone(value, at: location)
        }

        public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
            try value.clonedFrom(
                source, Key.self, Valued.self, State.self,
                EntryDrops(
                    key: { (key: MapKey) throws(Panic) in try KeyGlue.drop(key) },
                    value: { (payload: Payload) throws(Panic) in try ValueGlue.drop(payload) }))
        }
    }
}

extension HashSet {
    /// `Clone` of a set whose elements have glue, which its `clone_from` drops.
    public enum CloneDropping<Element: CloneWitness, State: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == Held, State.Value == Hasher, Glue.Value == Held {
        public typealias Value = HashSet<Held, Hasher>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            try Clone<Element, State>.clone(value, at: location)
        }

        public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
            try value.map.clonedFrom(
                source.map, Element.self, Copied<()>.self, State.self,
                EntryDrops(key: { (element: Held) throws(Panic) in try Glue.drop(element) }, value: nil))
        }
    }
}
