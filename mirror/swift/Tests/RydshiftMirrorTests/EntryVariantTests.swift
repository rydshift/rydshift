import Testing

@testable import RydshiftMirror

/// What a map's entries drop, in order.
private final class EntryLog {
    var dropped: [Swift.String] = []

    func dropKey(_ key: UInt32) throws(Panic) { dropped.append("key \(key)") }
    func dropValue(_ value: Int32) throws(Panic) { dropped.append("value \(value)") }

    var entries: EntryDrops<UInt32, Int32> {
        EntryDrops(
            key: { (key: UInt32) throws(Panic) in try self.dropKey(key) },
            value: { (value: Int32) throws(Panic) in try self.dropValue(value) })
    }
}

@Test(.stdLocations) func anOccupiedHashEntryReadsReplacesAndRemovesItsPair() throws {
    let log = EntryLog()
    let map: HashMap<UInt32, Int32, RandomState> = try .new(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    _ = try map.insert(1, 10, log.entries)
    let occupied = try map.entry(1, log.entries)
    #expect(occupied.isOccupied)
    #expect(log.dropped == ["key 1"])
    #expect(occupied.get() == 10)
    let place = occupied.getMut()
    place.value += 1
    #expect(occupied.insert(20) == 11)
    #expect(try map.get(1) == 20)
    #expect(try occupied.remove(log.dropKey) == 20)
    #expect(log.dropped == ["key 1", "key 1"])
    #expect(map.isEmpty)
    try occupied.drop(log.dropKey)
    #expect(log.dropped.count == 2)
}

@Test(.stdLocations) func aVacantHashEntryInsertsAnEntryItThenHolds() throws {
    let log = EntryLog()
    let map: HashMap<UInt32, Int32, RandomState> = try .new(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    let vacant = try map.entry(2, log.entries)
    #expect(!vacant.isOccupied)
    #expect(vacant.key == 2)
    let occupied = try vacant.insertEntry(30, log.dropValue)
    #expect(occupied.isOccupied)
    #expect(occupied.get() == 30)
    _ = try occupied.insertEntry(31, log.dropValue)
    #expect(log.dropped == ["value 30"])
    let (key, value) = occupied.removeEntry()
    #expect(key == 2 && value == 31)
    try occupied.drop(log.dropKey)
    #expect(log.dropped == ["value 30"])
}

@Test(.stdLocations) func aTreeEntryOfEitherVariantIsTheEntryItself() throws {
    let log = EntryLog()
    let map = BTreeMap<UInt32, Int32>.new(Ordered<UInt32>.self, log.entries)
    _ = try map.insert(1, 10)
    let occupied = try map.entry(1)
    #expect(occupied.isOccupied)
    let place = occupied.getMut()
    place.value += 5
    #expect(occupied.get() == 15)
    #expect(occupied.insert(16) == 15)
    #expect(try occupied.remove() == 16)
    #expect(log.dropped == ["key 1", "key 1"])
    let vacant = try map.entry(2)
    #expect(!vacant.isOccupied)
    let inserted = try vacant.insertEntry(20)
    #expect(inserted.isOccupied && inserted.get() == 20)
    try inserted.drop()
    #expect(log.dropped.count == 2)
    let (key, value) = inserted.removeEntry()
    #expect(key == 2 && value == 20)
    #expect(map.isEmpty)
}

@Test(.stdLocations) func aPollOfAResultGivesWhatItHoldsOrTheErrorTried() {
    let failed: Poll<RustResult<UInt8, Int32>> = .ready(.err(4))
    #expect(failed.readyError() == 4)
    let ready: Poll<RustResult<UInt8, Int32>> = .ready(.ok(7))
    #expect(ready.readyError() == nil)
    #expect(ready.readyOk().readyValue == 7)
    let pending: Poll<RustResult<UInt8, Int32>> = .pending
    #expect(pending.readyError() == nil && pending.readyOk().isPending)
    let item: Poll<RustResult<UInt8, Int32>?> = .ready(.some(.ok(3)))
    #expect(item.readySomeError() == nil)
    #expect(item.readySomeOk().readyValue == 3)
    let ended: Poll<RustResult<UInt8, Int32>?> = .ready(nil)
    #expect(ended.readySomeError() == nil && ended.readySomeOk().readyValue == nil)
    let erred: Poll<RustResult<UInt8, Int32>?> = .ready(.some(.err(9)))
    #expect(erred.readySomeError() == 9)
}
