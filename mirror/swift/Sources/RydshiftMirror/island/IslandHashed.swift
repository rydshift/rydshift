// The codecs of a hash map and set, and of what makes their hashers: the collection's hasher, then
// the size of an entry and how many buckets its table has, its length, and how its table places
// its entries: in the order they were inserted, each after its hash, or where their hashes put
// them, as the control byte of each bucket and then the entries of the full ones. The table is
// made again of those, so it grows, iterates and probes as the one it is a copy of, and no key is
// hashed or compared to make it.

/// How the keys of a hash map or set that crosses hash and compare once the program holds it.
public struct IslandHashing<Key, State> {
    let hashOf: (State, Key) throws(Panic) -> UInt64
    let keyEq: (Key, Key, Location) throws(Panic) -> Swift.Bool

    public init<Hashing: HashWitness, Comparing: PartialEqWitness, Building: BuildHasherWitness>(
        _ hashing: Hashing.Type, _ comparing: Comparing.Type, _ building: Building.Type
    ) where Hashing.Value == Key, Comparing.Value == Key, Comparing.Other == Key, Building.Value == State {
        hashOf = { (state: State, key: Key) throws(Panic) in try Building.hashOne(state, key, Hashing.self) }
        keyEq = { (key: Key, other: Key, location: Location) throws(Panic) in
            try Comparing.eq(key, other, at: location)
        }
    }

    private init() {
        hashOf = { (_: State, _: Key) throws(Panic) in
            fatalError("rydshift: a hash map of keys with no hash hashes one")
        }
        keyEq = { (_: Key, _: Key, _: Location) throws(Panic) in
            fatalError("rydshift: a hash map of keys with no equality compares two")
        }
    }

    /// Of keys that do not hash: the collection was never given one.
    public static var unasked: IslandHashing<Key, State> { IslandHashing() }
}

/// The codec of `BuildHasherDefault<H>`, which holds nothing.
public enum IslandDefaultedHashers<Hasher> {
    public static var codec: IslandCodec<BuildHasherDefault<Hasher>> {
        IslandCodec(
            encode: { (_: BuildHasherDefault<Hasher>, _: inout IslandWriter) throws(Panic) in },
            decode: { (_: inout IslandReader) throws(Panic) -> BuildHasherDefault<Hasher> in BuildHasherDefault() })
    }
}

/// The entries come in the order they were inserted, each after its hash.
private let hashed: UInt8 = 1
/// The entries are where their hashes put them.
private let placed: UInt8 = 2
/// What stands for the size of an entry where the code that made the table was told none.
private let unsized = UInt64.max

extension RawTable {
    /// Writes how the table is laid out, then each of its entries as `entry` writes one.
    func write(
        _ writer: inout IslandWriter, _ entry: (Element, inout IslandWriter) throws(Panic) -> Void
    ) throws(Panic) {
        writer.number(itemSize.map { (size: Swift.Int) in UInt64(size) } ?? unsized)
        writer.number(UInt64(bucketMask == 0 ? 0 : buckets))
        try writer.length(items)
        if let inserted {
            writer.number(hashed)
            for index in fullIndices() {
                writer.number(inserted.hashes[index])
                try entry(item(index), &writer)
            }
            return
        }
        writer.number(placed)
        writer.raw(ctrl[..<slots.count])
        for slot in slots {
            if let held = slot { try entry(held, &writer) }
        }
    }

    /// The table `write` wrote, whose entries `entry` reads.
    static func read(
        _ group: TableGroup, _ reader: inout IslandReader,
        _ entry: (inout IslandReader) throws(Panic) -> Element
    ) throws(Panic) -> RawTable<Element> {
        let written = try reader.number(UInt64.self)
        let counted = try reader.number(UInt64.self)
        let length = try reader.length()
        guard let buckets = Swift.Int(exactly: counted), buckets == 0 || (buckets >= 4 && buckets.nonzeroBitCount == 1),
              written == unsized || Swift.Int(exactly: written) != nil
        else { fatalError("rydshift: a hash table of the island's answer has \(counted) buckets of \(written) bytes") }
        let size = written == unsized ? nil : Swift.Int(written)
        let table: RawTable<Element>
        switch try reader.number(UInt8.self) {
        case hashed:
            table = buckets == 0 ? .empty(group, size, inInsertionOrder: true) : .insertedOfBuckets(group, size, buckets)
            guard length <= table.growthLeft else {
                fatalError("rydshift: a hash table of the island's answer holds \(length) entries in \(buckets) buckets")
            }
            for _ in 0..<length {
                let hash = try reader.number(UInt64.self)
                _ = table.place(hash, try entry(&reader))
            }
        case placed:
            table = buckets == 0 ? .empty(group, size) : .ofBuckets(group, size, buckets)
            for (index, tag) in try reader.take(buckets).enumerated() where tag != TableGroup.empty {
                // A bucket an entry was taken out of gives no room back.
                table.setCtrl(index, tag)
                table.growthLeft -= 1
                if tag == TableGroup.deleted { continue }
                table.slots[index] = try entry(&reader)
                table.items += 1
            }
        case let kind:
            fatalError("rydshift: the byte \(kind) of the island's answer names no store of a hash table")
        }
        guard table.items == length, table.growthLeft >= 0 else {
            fatalError("rydshift: a hash table of the island's answer holds \(table.items) entries, and says \(length)")
        }
        return table
    }
}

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

    /// `HashMap<K, V, S>`, whose keys `keys` hashes and compares once the program holds it.
    public static func hashMap<Key, Payload, State>(
        _ key: IslandCodec<Key>, _ value: IslandCodec<Payload>, _ state: IslandCodec<State>, _ group: TableGroup,
        keys: IslandHashing<Key, State> = .unasked
    ) -> IslandCodec<HashMap<Key, Payload, State>> {
        IslandCodec(
            encode: { (map: HashMap<Key, Payload, State>, writer: inout IslandWriter) throws(Panic) in
                try state.encode(map.state, &writer)
                try map.table.write(&writer) {
                    (entry: (key: Key, value: Payload), writer: inout IslandWriter) throws(Panic) in
                    try key.encode(entry.key, &writer)
                    try value.encode(entry.value, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> HashMap<Key, Payload, State> in
                let held = try state.decode(&reader)
                let table = try RawTable<(key: Key, value: Payload)>.read(group, &reader) {
                    (reader: inout IslandReader) throws(Panic) in
                    let found = try key.decode(&reader)
                    return (key: found, value: try value.decode(&reader))
                }
                return HashMap(
                    held, { (key: Key) throws(Panic) in try keys.hashOf(held, key) }, keys.keyEq, table)
            },
            // What builds its hashers, then each key and its value.
            parts: IslandParts.listed(HashMap<Key, Payload, State>.self, value, { (map: HashMap<Key, Payload, State>, index: Swift.Int) in
                let values = map.valuesMut().items
                return index >= 2 && index % 2 == 0 && index / 2 - 1 < values.count ? values[index / 2 - 1] : nil
            }, keys: (key, { (map: HashMap<Key, Payload, State>, index: Swift.Int) -> Key? in
                let full = map.table.fullIndices()
                return index % 2 == 1 && index / 2 < full.count ? map.table.item(full[index / 2]).key : nil
            }), lying: { (map: HashMap<Key, Payload, State>, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                let full = map.table.fullIndices()
                guard case .entries(let entry) = row, index > 0, (index - 1) / 2 < full.count else { return nil }
                let bucket = full[(index - 1) / 2]
                return map.table.entryPlace(bucket, entry).at(index % 2 == 1 ? entry.key : entry.value)
            }))
    }

    /// `HashSet<T, S>`: the map of its elements.
    public static func hashSet<Element, State>(
        _ element: IslandCodec<Element>, _ state: IslandCodec<State>, _ group: TableGroup,
        keys: IslandHashing<Element, State> = .unasked
    ) -> IslandCodec<HashSet<Element, State>> {
        let map = hashMap(element, IslandCodecs.unit, state, group, keys: keys)
        return IslandCodec(
            encode: { (set: HashSet<Element, State>, writer: inout IslandWriter) throws(Panic) in
                try map.encode(set.map, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> HashSet<Element, State> in
                HashSet(try map.decode(&reader))
            },
            // What builds its hashers, then each element, a key of the map.
            parts: IslandParts.listed(HashSet<Element, State>.self, element, { (set: HashSet<Element, State>, index: Swift.Int) in
                let full = set.map.table.fullIndices()
                guard index > 0, index <= full.count else { return nil }
                return RawPointers.fixed(set.map.table.item(full[index - 1]).key)
            }, lying: { (set: HashSet<Element, State>, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                let full = set.map.table.fullIndices()
                guard case .entries(let entry) = row, index > 0, index <= full.count else { return nil }
                return set.map.table.entryPlace(full[index - 1], entry).at(entry.key)
            }))
    }
}
