import Testing

@testable import RydshiftMirror

private typealias Bytes = HashMap<UInt8, UInt8, RandomState>

/// A state of the keys 1 and 2.
private func keyed() -> RandomState { RandomState(k0: 1, k1: 2) }

/// The keys 1 and 2, as a state is written.
private let stateBytes: [UInt8] = [1, 0, 0, 0, 0, 0, 0, 0] + [2, 0, 0, 0, 0, 0, 0, 0]

private func word(_ value: UInt64) -> [UInt8] {
    (0..<8).map { (index: Swift.Int) in UInt8(truncatingIfNeeded: value >> (8 * UInt64(index))) }
}

private func length(_ value: UInt32) -> [UInt8] {
    (0..<4).map { (index: Swift.Int) in UInt8(truncatingIfNeeded: value >> (8 * UInt32(index))) }
}

/// What `codec` writes of `value` in a call to a function that reads no address, which lends its
/// runs and text as values of their own.
private func written<Value>(_ codec: IslandCodec<Value>, _ value: Value) throws -> [UInt8] {
    var writer = IslandWriter()
    writer.placesText = false
    try codec.encode(value, &writer)
    return writer.bytes
}

private func read<Value>(_ codec: IslandCodec<Value>, _ bytes: [UInt8]) throws -> Value {
    var reader = IslandReader(bytes: bytes)
    let value = try codec.decode(&reader)
    try reader.finish()
    return value
}

private func mapOf(_ room: Swift.UInt, _ entries: [(UInt8, UInt8)], _ group: TableGroup = .wide) throws -> Bytes {
    let map = try Bytes.with(
        state: keyed(), capacity: room, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self,
        RandomState.BuildHasher.self, 2, group)
    for (key, value) in entries { _ = try map.insert(key, value) }
    return map
}

/// How bytes hash and compare in a map of `RandomState`.
private var keys: IslandHashing<UInt8, RandomState> {
    IslandHashing(Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self, RandomState.BuildHasher.self)
}

private func maps(_ group: TableGroup = .wide) -> IslandCodec<Bytes> {
    IslandCodecs.hashMap(IslandCodecs.u8, IslandCodecs.u8, IslandCodecs.randomState, group, keys: keys)
}

/// `entry` after the hash of its first byte, its key.
private func hashedEntry(_ entry: [UInt8]) throws -> [UInt8] {
    word(try RandomState.BuildHasher.hashOne(keyed(), entry[0], Integer<UInt8>.Hash.self)) + entry
}

@Test func aHashMapIsItsTableThenItsEntriesInTheOrderTheyCame() throws {
    // A wide group's smallest table of entries of two bytes has eight buckets.
    let map = try mapOf(3, [(5, 50), (1, 10), (3, 30)])
    let entries = try hashedEntry([5, 50]) + hashedEntry([1, 10]) + hashedEntry([3, 30])
    #expect(try written(maps(), map) == stateBytes + word(2) + word(8) + length(3) + [1] + entries)
}

@Test func aHashMapIsReadBackInOrderWithItsRoomAndKeys() throws {
    let entries = try hashedEntry([9, 4]) + hashedEntry([2, 1])
    let map = try read(maps(), stateBytes + word(2) + word(16) + length(2) + [1] + entries)
    #expect(map.entries.map { (entry: (key: UInt8, value: UInt8)) in [entry.key, entry.value] } == [[9, 4], [2, 1]])
    #expect(map.capacity == 14)
    #expect(map.state.k0 == 1 && map.state.k1 == 2)
    #expect(try map.insert(2, 3) == 1)
}

/// A table whose hashes place its entries is read back bucket for bucket: one full, and one an
/// entry was taken out of, which gives no room back.
@Test func aHashMapIsReadBackWhereItsHashesPutItsEntries() throws {
    let bytes = stateBytes + word(2) + word(4) + length(1) + [2] + [0xFF, 0x2A, 0x80, 0xFF] + [9, 4]
    let map = try read(maps(), bytes)
    #expect(map.entries.map { (entry: (key: UInt8, value: UInt8)) in [entry.key, entry.value] } == [[9, 4]])
    #expect(map.capacity == 2)
    #expect(try written(maps(), map) == bytes)
}

/// A small table's room follows the size of its entries where its groups are narrow, so a map
/// read back grows as the island's would.
@Test func aHashMapReadBackGrowsByTheSizeOfTheIslandsEntries() throws {
    let ofBytes = try read(maps(.neon), stateBytes + word(1) + word(0) + length(0) + [1])
    _ = try ofBytes.insert(1, 1)
    #expect(ofBytes.capacity == 7)
    let ofWords = try read(maps(.neon), stateBytes + word(8) + word(0) + length(0) + [1])
    _ = try ofWords.insert(1, 1)
    #expect(ofWords.capacity == 3)
}

@Test func aHashSetIsTheMapOfItsElements() throws {
    let sets = IslandCodecs.hashSet(IslandCodecs.u8, IslandCodecs.randomState, .wide, keys: keys)
    let map = try HashMap<UInt8, (), RandomState>.with(
        state: keyed(), capacity: 14, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self,
        RandomState.BuildHasher.self, 1, .wide)
    _ = try map.insert(4, ())
    _ = try map.insert(2, ())
    let bytes = try stateBytes + word(1) + word(16) + length(2) + [1] + hashedEntry([4]) + hashedEntry([2])
    #expect(try written(sets, HashSet(map)) == bytes)
    let set = try read(sets, bytes)
    #expect(set.map.entries.map { (entry: (key: UInt8, value: ())) in entry.key } == [4, 2])
    #expect(set.map.capacity == 14)
}

@Test func aRandomStateIsItsKeys() throws {
    #expect(try written(IslandCodecs.randomState, keyed()) == stateBytes)
    let keys = try read(IslandCodecs.randomState, stateBytes)
    #expect(keys.k0 == 1 && keys.k1 == 2)
}

/// A tree is read back node by node, so it compares a key sought with the keys the original does.
@Test func aTreeIsReadBackInTheShapeItHas() throws {
    let trees = IslandCodecs.btreeMap(
        IslandCodecs.u8, IslandCodecs.u8, keys: IslandOrdering(Integer<UInt8>.Ord.self))
    let tree = BTreeMap<UInt8, UInt8>.new(Integer<UInt8>.Ord.self)
    for index in UInt8(0)..<150 { _ = try tree.insert(UInt8((Swift.Int(index) * 7) % 150), index) }
    let bytes = try written(trees, tree)
    let copied = try read(trees, bytes)
    #expect(try written(trees, copied) == bytes)
    #expect(copied.root?.height == tree.root?.height)
    #expect(try copied.insert(7, 200) == 1)
}

/// A deque begins where it did in its buffer, so its two slices are the original's.
@Test func aDequeIsReadBackWhereItBegins() throws {
    let deque = VecDeque<UInt8>(elements: [1, 2, 3], head: 3, growth: VecGrowth(size: 1, align: 1), cap: 4)
    let deques = IslandCodecs.vecDeque(IslandCodecs.u8)
    let bytes = length(3) + [1, 2, 3] + word(4) + word(1) + word(1) + word(3)
    #expect(try written(deques, deque) == bytes)
    let copied = try read(deques, bytes)
    #expect(copied.elements == [1, 2, 3] && copied.head == 3)
}
