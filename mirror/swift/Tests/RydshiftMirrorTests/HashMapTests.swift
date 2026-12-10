import Testing

@testable import RydshiftMirror

/// `BuildHasherDefault<DefaultHasher>`, whose maps iterate in an order a program sees.
typealias Seen = BuildHasherDefault<DefaultHasher>
typealias SeenBuilding = Seen.BuildHasher<DefaultHasher.Hasher, DefaultHasher.Default>

func seenMap<Key, Payload, Hashing: HashWitness, Comparing: PartialEqWitness>(
    _ hashing: Hashing.Type, _ comparing: Comparing.Type, size: Swift.Int
) throws -> HashMap<Key, Payload, Seen> where Hashing.Value == Key, Comparing.Value == Key, Comparing.Other == Key {
    try HashMap.withHasher(Seen(), hashing, comparing, SeenBuilding.self, size, .wide)
}

func keys<Key, Payload, State>(_ map: HashMap<Key, Payload, State>) throws -> [Key] {
    var keys: [Key] = []
    let iterator = map.keys()
    while let key = try iterator.next() { keys.append(key) }
    return keys
}

// Each value is what Rust's map gives on x86-64, whose tables read sixteen control bytes at once.
@Test(.stdLocations) func aMapGrowsAndIteratesAsRustsTable() throws {
    let map: HashMap<UInt32, UInt8, Seen> = try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 8)
    var capacities: [Swift.UInt] = []
    for key in UInt32(0)..<40 {
        _ = try map.insert(key * 7, UInt8(key))
        capacities.append(map.capacity)
    }
    #expect(capacities == [3, 3, 3, 7, 7, 7, 7] + [Swift.UInt](repeating: 14, count: 7)
        + [Swift.UInt](repeating: 28, count: 14) + [Swift.UInt](repeating: 56, count: 12))
    #expect(try keys(map) == [
        70, 133, 168, 49, 98, 210, 119, 196, 175, 252, 105, 63, 189, 245, 266, 28, 56, 259, 21, 77, 84, 14, 7, 35,
        126, 147, 161, 140, 0, 203, 238, 273, 42, 112, 154, 182, 217, 224, 231, 91,
    ])
    for key in stride(from: UInt32(0), to: 40, by: 3) { _ = try map.remove(key * 7) }
    #expect(try keys(map) == [
        70, 133, 49, 98, 119, 196, 175, 245, 266, 28, 56, 259, 77, 14, 7, 35, 161, 140, 203, 238, 112, 154, 182,
        217, 224, 91,
    ])
    #expect(map.capacity == 48)
    for key in UInt32(100)..<130 { _ = try map.insert(key, 1) }
    let refilled: [UInt32] = [
        70, 133, 123, 101, 49, 98, 103, 106, 110, 111, 114, 119, 109, 118, 196, 125, 128, 175, 107, 100, 105, 129,
        124, 121, 245, 266, 28, 56, 113, 259, 77, 127, 14, 7, 35, 115, 108, 161, 140, 126, 203, 238, 117, 112, 154,
        182, 217, 224, 102, 104, 91, 116, 120, 122,
    ]
    #expect(try keys(map) == refilled)
    #expect(map.capacity == 54)
    try map.shrinkToFit()
    #expect(try keys(map) == refilled)
    #expect(map.capacity == 54)
    // Room that cannot be counted leaves the map as it is, as `shrink_to` does.
    try map.shrinkTo(Swift.UInt.max)
    #expect(map.capacity == 54)
}

@Test(.stdLocations) func aTableOfSmallEntriesStartsLarger() throws {
    let small: HashMap<UInt8, (), Seen> = try seenMap(Integer<UInt8>.Hash.self, Primitive<UInt8>.self, size: 1)
    _ = try small.insert(1, ())
    #expect(small.capacity == 14)
    let table: HashMap<UInt32, UInt32, Seen> = try .withCapacityAndHasher(
        3, Seen(), Integer<UInt32>.Hash.self, Primitive<UInt32>.self, SeenBuilding.self, 8, .wide)
    #expect(table.capacity == 3)
    try table.reserve(100)
    #expect(table.capacity == 112)
}

@Test(.stdLocations) func mapsAndSetsAreWrittenAsRustsAre() throws {
    let map: HashMap<UInt16, Unicode.Scalar, Seen> = try seenMap(Integer<UInt16>.Hash.self, Primitive<UInt16>.self, size: 8)
    try map.extend(Elements([(1, "a"), (2, "b"), (300, "c")], .sequential))
    #expect(try debugged(map, HashMap<UInt16, Unicode.Scalar, Seen>.Debug<Integer<UInt16>.Debug, Char.Debug>.self)
        == "{2: 'b', 1: 'a', 300: 'c'}")
    let words: HashSet<Str, Seen> = try .withHasher(Seen(), Str.Hash.self, Primitive<Str>.self, SeenBuilding.self, 16, .wide)
    try words.extend(Elements([str("a"), str("bb"), str("ccc"), str("dd"), str("e")], .sequential))
    #expect(try debugged(words, HashSet<Str, Seen>.Debug<Str.Debug>.self) == "{\"bb\", \"ccc\", \"dd\", \"a\", \"e\"}")
}

@Test(.stdLocations) func aMapFindsReplacesAndRemovesByKey() throws {
    let map: HashMap<UInt32, UInt8, RandomState> = try .new(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    #expect(try map.insert(1, 10) == nil)
    #expect(try map.insert(1, 11) == 10)
    #expect(try map.get(1) == 11)
    #expect(try map.get(2) == nil)
    try map.getMut(1)?.value = 12
    #expect(try map.index(1, at: testPanicLocation) == 12)
    #expect(panicked { () throws(Panic) in _ = try map.index(3, at: testPanicLocation) } == "no entry found for key")
    #expect(try map.remove(1) == 12)
    #expect(map.isEmpty)
}

/// Whether the hashes of the keys that share it panic.
private final class Fuse {
    var lit = false
}

/// A key equal to another of its `key`, which says which it is by its `id`, and whose hash
/// panics once its fuse is lit, as a program's `Hash` may.
private struct FusedKey {
    let key: UInt32
    let id: UInt32
    let fuse: Fuse?
}

private enum FusedHash: HashWitness {
    typealias Value = FusedKey

    static func hash<State, Hashing: HasherWitness>(
        _ value: FusedKey, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        if value.fuse?.lit == true {
            try Panics.raise("hash of \(value.key) panics", at: testPanicLocation)
        }
        try Integer<UInt32>.Hash.hash(value.key, state, hashing)
    }
}

private enum FusedEq: PartialEqWitness {
    typealias Value = FusedKey
    typealias Other = FusedKey

    static func eq(_ value: FusedKey, _ other: FusedKey, at location: Location) throws(Panic) -> Swift.Bool {
        value.key == other.key
    }
}

/// The drops a map runs of its keys and values, in order; the drop of `panicking` panics.
private final class DropLog {
    var dropped: [Swift.String] = []
    var panicking: Int32?

    func dropKey(_ key: FusedKey) throws(Panic) {
        dropped.append("key \(key.key)#\(key.id)")
    }

    func dropValue(_ value: Int32) throws(Panic) {
        dropped.append("value \(value)")
        if value == panicking {
            try Panics.raise("drop of \(value) panics", at: testPanicLocation)
        }
    }

    /// The drop of an entry an iterator holds: its key, then its value.
    func dropPair(_ entry: (FusedKey, Int32)) throws(Panic) {
        try dropKey(entry.0)
        try dropValue(entry.1)
    }

    var entries: EntryDrops<FusedKey, Int32> { EntryDrops(key: dropKey, value: dropValue) }
}

private func fused(_ key: UInt32, _ id: UInt32, _ fuse: Fuse? = nil) -> FusedKey {
    FusedKey(key: key, id: id, fuse: fuse)
}

private func fusedMap() throws -> HashMap<FusedKey, Int32, Seen> {
    try seenMap(FusedHash.self, FusedEq.self, size: 8)
}

/// A map of the keys from 1 through `last`, each its own id, each value ten times its key.
private func filledMap(_ last: UInt32, _ log: DropLog, _ fuse: Fuse? = nil) throws -> HashMap<FusedKey, Int32, Seen> {
    let map = try fusedMap()
    for key in UInt32(1)...last { _ = try map.insert(fused(key, key, fuse), Int32(key) * 10, log.entries) }
    return map
}

/// What `DropLog` records of the entries of `keys` a filled map holds, in order.
private func drops<Keys: Sequence>(of keys: Keys) -> [Swift.String] where Keys.Element == FusedKey {
    keys.flatMap { (key: FusedKey) in ["key \(key.key)#\(key.id)", "value \(Int32(key.key) * 10)"] }
}

private func madePanics() throws(Panic) -> Int32 {
    try Panics.raise("made", at: testPanicLocation)
}

@Test(.stdLocations) func anInsertKeepsTheKeyItHoldsAndDropsTheOneItIsGiven() throws {
    let log = DropLog()
    let map = try fusedMap()
    #expect(try map.insert(fused(1, 100), 10, log.entries) == nil)
    #expect(try map.insert(fused(1, 200), 11, log.entries) == 10)
    #expect(log.dropped == ["key 1#200"])
    #expect(try map.remove(fused(1, 300), log.entries) == 11)
    #expect(log.dropped == ["key 1#200", "key 1#100"])
    #expect(try map.remove(fused(1, 400), log.entries) == nil)
    #expect(log.dropped == ["key 1#200", "key 1#100"])
}

@Test(.stdLocations) func anInsertWhoseHashPanicsDropsTheValueThenTheKey() throws {
    let log = DropLog()
    let map = try filledMap(1, log)
    let fuse = Fuse()
    fuse.lit = true
    #expect(panicked { () throws(Panic) in try map.insert(fused(7, 700, fuse), 70, log.entries) } == "hash of 7 panics")
    #expect(log.dropped == ["value 70", "key 7#700"])
    #expect(map.len == 1)
}

@Test(.stdLocations) func aRehashInPlaceWhoseHashPanicsDropsWhatItLeavesUnplaced() throws {
    let log = DropLog()
    let fuse = Fuse()
    let map = try filledMap(5, log, fuse)
    let order = try keys(map)
    let capacity = map.capacity
    fuse.lit = true
    let rehashed = panicked { () throws(Panic) in try map.table.rehashInPlace(map.rehash, map.entryDrop(log.entries)) }
    #expect(rehashed == "hash of \(order[0].key) panics")
    #expect(log.dropped == drops(of: order))
    #expect(map.isEmpty)
    #expect(map.capacity == capacity)
}

@Test(.stdLocations) func aClearDropsEachEntryUntilADropPanics() throws {
    let log = DropLog()
    let map = try filledMap(4, log)
    let order = try keys(map)
    let capacity = map.capacity
    try filledMap(4, log).clear(log.entries)
    #expect(log.dropped == drops(of: order))
    log.dropped = []
    log.panicking = Int32(order[1].key) * 10
    #expect(panicked { () throws(Panic) in try map.clear(log.entries) } == "drop of \(Int32(order[1].key) * 10) panics")
    #expect(log.dropped == drops(of: order[...1]))
    #expect(map.isEmpty)
    #expect(map.capacity == capacity)
}

@Test(.stdLocations) func aRetainDropsWhatItRemoves() throws {
    let log = DropLog()
    let map = try filledMap(6, log)
    let order = try keys(map)
    try map.retain({ (key: FusedKey, _: MutRef<Int32>) throws(Panic) in key.key % 2 == 0 }, log.entries)
    #expect(log.dropped == drops(of: order.filter { (key: FusedKey) in key.key % 2 == 1 }))
    #expect(map.len == 3)
}

@Test(.stdLocations) func anEntryDropsTheKeyItIsGivenWhereItIsOccupied() throws {
    let log = DropLog()
    let map = try filledMap(1, log)
    let occupied = try map.entry(fused(1, 200), log.entries)
    #expect(log.dropped == ["key 1#200"])
    #expect(try occupied.orInsert(11, log.dropValue).value == 10)
    #expect(log.dropped == ["key 1#200", "value 11"])
    try occupied.drop(log.dropKey)
    #expect(log.dropped == ["key 1#200", "value 11"])
    let vacant = try map.entry(fused(2, 300), log.entries)
    try vacant.drop(log.dropKey)
    #expect(log.dropped == ["key 1#200", "value 11", "key 2#300"])
    let made = try map.entry(fused(3, 400), log.entries)
    #expect(panicked { () throws(Panic) in try made.orInsertWith(madePanics, log.dropKey) } == "made")
    #expect(log.dropped == ["key 1#200", "value 11", "key 2#300", "key 3#400"])
    #expect(try map.entry(fused(4, 500), log.entries).orInsert(40, log.dropValue).value == 40)
    #expect(log.dropped.count == 4)
    #expect(map.len == 2)
}

@Test(.stdLocations) func aDrainDropsWhatItStillHoldsAndADropThatPanicsLeavesNoBuckets() throws {
    let log = DropLog()
    let map = try filledMap(4, log)
    let order = try keys(map)
    let capacity = map.capacity
    let drain = map.drain().dropping(log.dropPair)
    #expect(try drain.next()?.0.key == order[0].key)
    #expect(map.isEmpty)
    #expect(map.capacity == capacity)
    log.panicking = Int32(order[2].key) * 10
    #expect(panicked { () throws(Panic) in try drain.drop() } == "drop of \(Int32(order[2].key) * 10) panics")
    #expect(log.dropped == drops(of: order[1...2]))
    #expect(map.capacity == 0)
}

@Test(.stdLocations) func anExtendDropsTheValueAKeyHeldAndWhatItsIteratorStillHolds() throws {
    let log = DropLog()
    let map = try filledMap(1, log)
    try map.extend(Elements([(fused(1, 200), 11), (fused(2, 300), 20)], .sequential).dropping(log.dropPair), log.entries)
    #expect(log.dropped == ["key 1#200", "value 10"])
    log.dropped = []
    let fuse = Fuse()
    fuse.lit = true
    let items = Elements([(fused(3, 400), 30), (fused(4, 500, fuse), 40), (fused(5, 600), 50)], .sequential)
        .dropping(log.dropPair)
    #expect(panicked { () throws(Panic) in try map.extend(items, log.entries) } == "hash of 4 panics")
    #expect(log.dropped == ["value 40", "key 4#500", "key 5#600", "value 50"])
    #expect(map.len == 3)
}

@Test(.stdLocations) func aMapGatheredFromAnIteratorDropsItThenWhatItHoldsAsAPanicUnwinds() throws {
    let log = DropLog()
    let fuse = Fuse()
    fuse.lit = true
    let items = Elements([(fused(1, 100), 10), (fused(2, 200, fuse), 20), (fused(3, 300), 30)], .sequential)
        .dropping(log.dropPair)
    let gathered = panicked { () throws(Panic) in
        try HashMap<FusedKey, Int32, Seen>.gathered(
            items, { () throws(Panic) in Seen() }, FusedHash.self, FusedEq.self, SeenBuilding.self, 8, .wide,
            log.entries)
    }
    #expect(gathered == "hash of 2 panics")
    #expect(log.dropped == ["value 20", "key 2#200", "key 3#300", "value 30", "key 1#100", "value 10"])
}

@Test(.stdLocations) func aSetDropsTheValueItIsGivenForOneItHoldsAndTheOneItRemoves() throws {
    let log = DropLog()
    let set: HashSet<FusedKey, Seen> = try .withHasher(Seen(), FusedHash.self, FusedEq.self, SeenBuilding.self, 8, .wide)
    let drops = EntryDrops<FusedKey, ()>(key: log.dropKey, value: nil)
    #expect(try set.insert(fused(1, 100), drops))
    #expect(!(try set.insert(fused(1, 200), drops)))
    #expect(try set.remove(fused(1, 300), drops))
    #expect(log.dropped == ["key 1#200", "key 1#100"])
    _ = try set.insert(fused(2, 400), drops)
    let drain = set.drain().dropping(log.dropKey)
    try drain.drop()
    #expect(log.dropped == ["key 1#200", "key 1#100", "key 2#400"])
    #expect(set.isEmpty)
}
