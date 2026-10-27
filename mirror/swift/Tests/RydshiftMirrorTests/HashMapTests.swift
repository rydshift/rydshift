import Testing

@testable import RydshiftMirror

/// `BuildHasherDefault<DefaultHasher>`, whose maps iterate in an order a program sees.
typealias Seen = BuildHasherDefault<DefaultHasher>
typealias SeenBuilding = Seen.BuildHasher<DefaultHasher.Hasher, DefaultHasher.Default>

func seenMap<K, V, Hashing: HashWitness, Comparing: PartialEqWitness>(
    _ hashing: Hashing.Type, _ comparing: Comparing.Type, size: Swift.Int
) throws -> HashMap<K, V, Seen> where Hashing.Value == K, Comparing.Value == K, Comparing.Other == K {
    try HashMap.withHasher(Seen(), hashing, comparing, SeenBuilding.self, size, .wide)
}

func keys<K, V, S>(_ map: HashMap<K, V, S>) throws -> [K] {
    var keys: [K] = []
    let iterator = map.keys()
    while let key = try iterator.next() { keys.append(key) }
    return keys
}

// Each value is what Rust's map gives on x86-64, whose tables read sixteen control bytes at once.
@Test func aMapGrowsAndIteratesAsRustsTable() throws {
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
}

@Test func aTableOfSmallEntriesStartsLarger() throws {
    let small: HashMap<UInt8, (), Seen> = try seenMap(Integer<UInt8>.Hash.self, Primitive<UInt8>.self, size: 1)
    _ = try small.insert(1, ())
    #expect(small.capacity == 14)
    let table: HashMap<UInt32, UInt32, Seen> = try .withCapacityAndHasher(
        3, Seen(), Integer<UInt32>.Hash.self, Primitive<UInt32>.self, SeenBuilding.self, 8, .wide)
    #expect(table.capacity == 3)
    try table.reserve(100)
    #expect(table.capacity == 112)
}

@Test func mapsAndSetsAreWrittenAsRustsAre() throws {
    let map: HashMap<UInt16, Unicode.Scalar, Seen> = try seenMap(Integer<UInt16>.Hash.self, Primitive<UInt16>.self, size: 8)
    try map.extend(Elements([(1, "a"), (2, "b"), (300, "c")], .sequential))
    #expect(try debugged(map, HashMap<UInt16, Unicode.Scalar, Seen>.Debug<Integer<UInt16>.Debug, Char.Debug>.self)
        == "{2: 'b', 1: 'a', 300: 'c'}")
    let words: HashSet<Str, Seen> = try .withHasher(Seen(), Str.Hash.self, Primitive<Str>.self, SeenBuilding.self, 16, .wide)
    try words.extend(Elements([str("a"), str("bb"), str("ccc"), str("dd"), str("e")], .sequential))
    #expect(try debugged(words, HashSet<Str, Seen>.Debug<Str.Debug>.self) == "{\"bb\", \"ccc\", \"dd\", \"a\", \"e\"}")
}

@Test func aMapFindsReplacesAndRemovesByKey() throws {
    let map: HashMap<UInt32, UInt8, RandomState> = try .new(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    #expect(try map.insert(1, 10) == nil)
    #expect(try map.insert(1, 11) == 10)
    #expect(try map.get(1) == 11)
    #expect(try map.get(2) == nil)
    try map.getMut(1)?.value = 12
    #expect(try map.index(1) == 12)
    #expect(panicked { () throws(Panic) in _ = try map.index(3) } == "no entry found for key")
    #expect(try map.remove(1) == 12)
    #expect(map.isEmpty)
}
