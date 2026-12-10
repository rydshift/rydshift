import Testing

@testable import RydshiftMirror

// Maps, sets and objects in a place both sides of a call reach: each change of a view is its
// source's as it ends, a value of the runtime's a change puts in a view is a view of the source's,
// and a view crossed back is its source.

private func widened(_ value: Int32) -> Int64 { Int64(value) }
private func narrowed(_ value: Int64) -> Int32 { Int32(truncatingIfNeeded: value) }

private func hashed<Payload>() throws -> HashMap<UInt32, Payload, Seen> {
    try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 8)
}

private func pairs<Key, Payload, State>(_ map: HashMap<Key, Payload, State>) -> [(Key, Payload)] {
    map.entries.map { (entry: (key: Key, value: Payload)) in (entry.key, entry.value) }
}

@Test(.stdLocations) func aPlacedHashMapMakesEachOfItsChangesTheSourcesInTheSameBuckets() throws {
    let source: HashMap<UInt32, Int32, Seen> = try hashed()
    for key in UInt32(0)..<6 { _ = try source.insert(key, Int32(key) * 10) }
    let view = source.placed(widened, narrowed)
    #expect(try view.insert(9, 90) == nil)
    #expect(try view.remove(2) == 20)
    try view.getMut(3)?.value = 33
    _ = try view.entry(11).orInsert(110)
    try view.retain { (key: UInt32, value: MutRef<Int64>) throws(Panic) in
        value.value += 1
        return key != 4
    }
    #expect(pairs(source).map { (pair: (UInt32, Int32)) in pair.0 } == pairs(view).map { (pair: (UInt32, Int64)) in pair.0 })
    #expect(try source.get(9) == 91)
    #expect(try source.get(3) == 34)
    #expect(try source.get(11) == 111)
    #expect(try source.get(2) == nil)
    #expect(try source.get(4) == nil)
    #expect(source.capacity == view.capacity)
    // Crossed back, the view is the map it is a view of.
    #expect(view.crossed(narrowed) === source)
    #expect(view.placed(narrowed, widened) === source)
    try view.clear()
    #expect(source.isEmpty)
}

@Test(.stdLocations) func aPlacedHashMapsValueAViewPutsInAndChangesAfterIsTheSources() throws {
    let source: HashMap<UInt32, Vec<Int32>, Seen> = try hashed()
    _ = try source.insert(1, Vec(elements: [1]))
    let view = source.placed(
        { (held: Vec<Int32>) in held.placed(widened, narrowed) },
        { (held: Vec<Int64>) in held.crossed(narrowed) })
    try view.get(1)?.push(2)
    _ = try view.insert(5, Vec(elements: []))
    try view.get(5)?.push(50)
    try view.getMut(5)?.value.push(51)
    #expect(try source.get(1)?.elements == [1, 2])
    #expect(try source.get(5)?.elements == [50, 51])
}

@Test(.stdLocations) func aPlacedHashMapTakesTheStateOfAMapPutInItsPlace() throws {
    let source: HashMap<UInt32, Int32, RandomState> = try .new(
        Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    _ = try source.insert(1, 1)
    let view = source.placed(widened, narrowed)
    let other: HashMap<UInt32, Int64, RandomState> = try .new(
        Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
    for key in UInt32(0)..<40 { _ = try other.insert(key, Int64(key)) }
    _ = view.replace(with: other)
    for key in UInt32(0)..<40 { #expect(try source.get(key) == Int32(key)) }
    _ = try view.insert(77, 7)
    #expect(try source.get(77) == 7)
}

@Test(.stdLocations) func aPlacedTreeMapMakesEachOfItsChangesTheSourcesKeepingWhatItLent() throws {
    let source = BTreeMap<Int32, Int32>.new(Ordered<Int32>.self)
    for key in Int32(0)..<40 { _ = try source.insert(key, key) }
    let view = source.placed(widened, narrowed)
    let entry = try view.entry(100)
    let place = try entry.orInsert(1000)
    place.value += 1
    #expect(try view.remove(3) == 3)
    try view.getMut(5)?.value = 55
    #expect(view.popFirst()?.0 == 0)
    try view.retain { (key: Int32, value: MutRef<Int64>) throws(Panic) in key % 7 != 0 }
    #expect(source.pairs.map { (pair: (Int32, Int32)) in pair.0 } == view.pairs.map { (pair: (Int32, Int64)) in pair.0 })
    #expect(try source.get(100) == 1001)
    #expect(try source.get(5) == 55)
    #expect(try source.get(3) == nil)
    #expect(try source.get(14) == nil)
    #expect(view.crossed(narrowed, widened) === source)
    let upper = try view.splitOff(30)
    #expect(source.len == view.len)
    #expect(upper.len == 10)
}

@Test(.stdLocations) func aPlacedTreeMapsValueAViewPutsInAndChangesAfterIsTheSources() throws {
    let source = BTreeMap<Int32, Vec<Int32>>.new(Ordered<Int32>.self)
    let view = source.placed(
        { (held: Vec<Int32>) in held.placed(widened, narrowed) },
        { (held: Vec<Int64>) in held.crossed(narrowed) })
    _ = try view.insert(2, Vec(elements: []))
    try view.get(2)?.push(20)
    _ = try view.entry(2).andModifyObject { (held: Vec<Int64>) throws(Panic) in try held.push(21) }
    #expect(try source.get(2)?.elements == [20, 21])
}

@Test(.stdLocations) func placedSetsMakeEachOfTheirChangesTheSources() throws {
    let hashed = HashSet<UInt32, Seen>(try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 4))
    let hashedView = hashed.placed({ (value: UInt32) in Int64(value) }, { (value: Int64) in UInt32(value) })
    _ = try hashedView.map.insert(4, ())
    #expect(try hashed.map.containsKey(4))
    let ordered = BTreeSet<Int32>(BTreeMap<Int32, ()>.new(Ordered<Int32>.self))
    let orderedView = ordered.placed(widened, narrowed)
    _ = try orderedView.map.insert(6, ())
    #expect(try ordered.map.containsKey(6))
}
