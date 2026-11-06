import Testing

@testable import RydshiftMirror

/// What was dropped, in order.
private final class Dropped {
    var log: [Int32] = []

    func drop(_ value: Int32) throws(Panic) {
        log.append(value)
    }

    var entries: EntryDrops<Int32, Int32> {
        EntryDrops(
            key: { (key: Int32) throws(Panic) in try self.drop(key) },
            value: { (value: Int32) throws(Panic) in try self.drop(value) })
    }
}

private func tree(_ dropped: Dropped) throws(Panic) -> BTreeMap<Int32, Int32> {
    let map = BTreeMap<Int32, Int32>.new(Ordered<Int32>.self, dropped.entries)
    for key in Int32(1)...3 { _ = try map.insert(key, key * 100) }
    return map
}

@Test(.stdLocations) func keysByValueDropEachValueAsItsKeyIsTaken() throws {
    let dropped = Dropped()
    let keys = MapHalves.keys(try tree(dropped).intoIter()) { (value: Int32) throws(Panic) in
        try dropped.drop(value)
    }
    #expect(try keys.next() == 1)
    #expect(try keys.nextBack() == 3)
    #expect(try keys.sizeHint() == (1, 1))
    try keys.drop()
    #expect(dropped.log == [100, 300, 2, 200])
}

@Test(.stdLocations) func valuesByValueDropEachKeyAsItsValueIsTaken() throws {
    let dropped = Dropped()
    let values = MapHalves.values(try tree(dropped).intoIter(), droppingKey: nil)
    #expect(try values.next() == 100)
    try values.drop()
    #expect(dropped.log == [2, 200, 3, 300])
}
