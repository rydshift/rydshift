import Testing

@testable import RydshiftMirror

// An entry given back across a call whose sides hold its map's values otherwise: each change
// through the entry of the view is the source map's as it ends.

private func widened(_ value: Int32) -> Int64 { Int64(value) }
private func narrowed(_ value: Int64) -> Int32 { Int32(truncatingIfNeeded: value) }
private func same(_ key: UInt32) -> UInt32 { key }

@Test(.stdLocations) func aPlacedHashEntryWritesItsValueAndWhatItInsertsIntoTheSource() throws {
    let source: HashMap<UInt32, Int32, Seen> = try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 8)
    _ = try source.insert(1, 10)
    let occupied = try source.entry(1).placedEntry(same, same, widened, narrowed)
    #expect(occupied.key == 1)
    let place = try occupied.orInsert(99)
    #expect(place.value == 10)
    place.value = 12
    #expect(try source.get(1) == 12)
    let vacant = try source.entry(7).placedEntry(same, same, widened, narrowed)
    #expect(try vacant.orInsert(70).value == 70)
    #expect(try source.get(7) == 70)
    #expect(source.len == 2)
}

@Test(.stdLocations) func aPlacedTreeEntryChangesTheSourceAtTheSamePair() throws {
    let source = BTreeMap<Int32, Int32>.new(Ordered<Int32>.self)
    for key in Int32(0)..<20 { _ = try source.insert(key, key) }
    let occupied = try source.entry(5).placedEntry(
        { (key: Int32) in key }, { (key: Int32) in key }, widened, narrowed)
    let place = try occupied.orInsert(0)
    #expect(place.value == 5)
    place.value = 55
    #expect(try source.get(5) == 55)
    let vacant = try source.entry(30).placedEntry(
        { (key: Int32) in key }, { (key: Int32) in key }, widened, narrowed)
    _ = try vacant.orInsert(300)
    #expect(try source.get(30) == 300)
}
