// The codecs of a hash map and set of `RandomState`, and of the state itself: the state's keys,
// the room the collection has, then, from the island, the size of an entry its table grows by,
// then its length and each key and its value, or each element, in the order it iterates. Both
// sides keep such a collection's entries in the order they were inserted, so its entries inserted
// again in that order, with the same keys and room, are the same collection.

extension IslandCodecs {
    /// `RandomState`: its keys.
    public static var randomState: IslandCodec<RandomState> {
        IslandCodec(
            encode: { (state: RandomState, writer: inout IslandWriter) throws(Panic) in
                writer.number(state.k0)
                writer.number(state.k1)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RandomState in
                let k0 = try reader.number(UInt64.self)
                return RandomState(k0: k0, k1: try reader.number(UInt64.self))
            })
    }

    /// `HashMap<K, V>` of `RandomState`, whose keys `Hashing` hashes and `Comparing` compares once
    /// the program holds it.
    public static func hashMap<Key, Payload, Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ key: IslandCodec<Key>, _ value: IslandCodec<Payload>, _ hashing: Hashing.Type,
        _ comparing: Comparing.Type, _ group: TableGroup
    ) -> IslandCodec<HashMap<Key, Payload, RandomState>>
    where Hashing.Value == Key, Comparing.Value == Key, Comparing.Other == Key {
        IslandCodec(
            encode: { (map: HashMap<Key, Payload, RandomState>, writer: inout IslandWriter) throws(Panic) in
                let entries = map.entries
                try IslandCodecs.room(map.state, map.capacity, entries.count, &writer)
                for entry in entries {
                    try key.encode(entry.key, &writer)
                    try value.encode(entry.value, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> HashMap<Key, Payload, RandomState> in
                let (state, capacity, size, length) = try IslandCodecs.room(&reader)
                let map = try HashMap<Key, Payload, RandomState>.with(
                    state: state, capacity: capacity, hashing, comparing, RandomState.BuildHasher.self, size,
                    group)
                for _ in 0..<length {
                    let held = try key.decode(&reader)
                    guard try map.insert(held, try value.decode(&reader)) == nil else {
                        fatalError("rydshift: the island's answer has a hash map with a key twice")
                    }
                }
                return map
            })
    }

    /// `HashSet<T>` of `RandomState`: the map of its elements.
    public static func hashSet<Element, Hashing: HashWitness, Comparing: PartialEqWitness>(
        _ element: IslandCodec<Element>, _ hashing: Hashing.Type, _ comparing: Comparing.Type,
        _ group: TableGroup
    ) -> IslandCodec<HashSet<Element, RandomState>>
    where Hashing.Value == Element, Comparing.Value == Element, Comparing.Other == Element {
        let map = hashMap(element, IslandCodecs.unit, hashing, comparing, group)
        return IslandCodec(
            encode: { (set: HashSet<Element, RandomState>, writer: inout IslandWriter) throws(Panic) in
                try map.encode(set.map, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> HashSet<Element, RandomState> in
                HashSet(try map.decode(&reader))
            })
    }

    /// What comes before a collection's entries, as the program writes it: its state, its room
    /// and its length. The island knows the size of an entry as its own.
    static func room(
        _ state: RandomState, _ capacity: Swift.UInt, _ length: Swift.Int, _ writer: inout IslandWriter
    ) throws(Panic) {
        try randomState.encode(state, &writer)
        writer.number(UInt64(capacity))
        try writer.length(length)
    }

    /// What comes before a collection's entries, as the island writes it: its state, its room, the
    /// size of an entry its table grows by, and its length, which the room holds.
    static func room(
        _ reader: inout IslandReader
    ) throws(Panic) -> (RandomState, Swift.UInt, Swift.Int, Swift.Int) {
        let state = try randomState.decode(&reader)
        let rawCapacity = try reader.number(UInt64.self)
        let rawSize = try reader.number(UInt64.self)
        let length = try reader.length()
        guard let capacity = Swift.UInt(exactly: rawCapacity), capacity >= Swift.UInt(length),
              let size = Swift.Int(exactly: rawSize)
        else { fatalError("rydshift: the island's answer has an invalid hash table room or entry size") }
        return (state, capacity, size, length)
    }
}
