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

private func written<Value>(_ codec: IslandCodec<Value>, _ value: Value) throws -> [UInt8] {
    var writer = IslandWriter()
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

private func maps() -> IslandCodec<Bytes> {
    IslandCodecs.hashMap(
        IslandCodecs.u8, IslandCodecs.u8, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self, .wide)
}

@Test func aHashMapIsItsKeysItsRoomThenItsEntriesInTheOrderTheyCame() throws {
    // A wide group's smallest table of entries of two bytes has room for seven.
    let map = try mapOf(3, [(5, 50), (1, 10), (3, 30)])
    #expect(try written(maps(), map) == stateBytes + word(7) + length(3) + [5, 50, 1, 10, 3, 30])
}

@Test func aHashMapIsReadBackInOrderWithItsRoomAndKeys() throws {
    let map = try read(maps(), stateBytes + word(14) + word(2) + length(2) + [9, 4, 2, 1])
    #expect(map.entries.map { (entry: (key: UInt8, value: UInt8)) in [entry.key, entry.value] } == [[9, 4], [2, 1]])
    #expect(map.capacity == 14)
    #expect(map.state.k0 == 1 && map.state.k1 == 2)
}

/// A small table's room follows the size of its entries where its groups are narrow, so a map
/// read back grows as the island's would.
@Test func aHashMapReadBackGrowsByTheSizeOfTheIslandsEntries() throws {
    let narrow = IslandCodecs.hashMap(
        IslandCodecs.u8, IslandCodecs.u8, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self, .neon)
    let ofBytes = try read(narrow, stateBytes + word(0) + word(1) + length(0))
    _ = try ofBytes.insert(1, 1)
    #expect(ofBytes.capacity == 7)
    let ofWords = try read(narrow, stateBytes + word(0) + word(8) + length(0))
    _ = try ofWords.insert(1, 1)
    #expect(ofWords.capacity == 3)
}

@Test func aHashSetIsTheMapOfItsElements() throws {
    let sets = IslandCodecs.hashSet(IslandCodecs.u8, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self, .wide)
    let map = try HashMap<UInt8, (), RandomState>.with(
        state: keyed(), capacity: 14, Integer<UInt8>.Hash.self, Integer<UInt8>.PartialEq.self,
        RandomState.BuildHasher.self, 1, .wide)
    _ = try map.insert(4, ())
    _ = try map.insert(2, ())
    #expect(try written(sets, HashSet(map)) == stateBytes + word(14) + length(2) + [4, 2])
    let set = try read(sets, stateBytes + word(14) + word(1) + length(2) + [4, 2])
    #expect(set.map.entries.map { (entry: (key: UInt8, value: ())) in entry.key } == [4, 2])
    #expect(set.map.capacity == 14)
}

@Test func aRandomStateIsItsKeys() throws {
    #expect(try written(IslandCodecs.randomState, keyed()) == stateBytes)
    let keys = try read(IslandCodecs.randomState, stateBytes)
    #expect(keys.k0 == 1 && keys.k1 == 2)
}
