import Testing

@testable import RydshiftMirror

typealias RandomMap<Payload> = HashMap<UInt32, Payload, RandomState>

func randomMap<Payload>(_ capacity: Swift.UInt = 0) throws -> RandomMap<Payload> {
    try .withCapacity(capacity, Integer<UInt32>.Hash.self, Primitive<UInt32>.self, 8, .wide)
}

@Test(.stdLocations) func aMapOfRandomStateIteratesInTheOrderItWasFilled() throws {
    let map: RandomMap<UInt8> = try randomMap()
    for key in UInt32(0)..<20 { _ = try map.insert(key * 7, UInt8(key)) }
    #expect(try keys(map) == (0..<20).map { UInt32($0) * 7 })
    #expect(map.capacity == 28)
    #expect(try map.remove(21) == 3)
    _ = try map.insert(0, 9)
    _ = try map.insert(21, 4)
    #expect(try keys(map) == (0..<20).filter { $0 != 3 }.map { UInt32($0) * 7 } + [21])
    #expect(try map.get(0) == 9)
    try map.shrinkToFit()
    #expect(try keys(map).last == 21)
    try map.clear()
    #expect(map.capacity == 28)
    _ = try map.insert(5, 1)
    #expect(try keys(map) == [5])
}

@Test(.stdLocations) func aFullTableOfRandomStateTakesItsFreedBucketsBeforeItGrows() throws {
    let map: RandomMap<UInt8> = try randomMap(14)
    for round in UInt32(0)..<100 {
        _ = try map.insert(round, 0)
        if round >= 13 { #expect(try map.remove(round - 13) == 0) }
        #expect(map.capacity == 14)
    }
    #expect(try keys(map) == Swift.Array(87..<100))
}

@Test(.stdLocations) func aMapOfRandomStateHoldsWhatAListOfItsEntriesDoes() throws {
    let map: RandomMap<UInt32> = try randomMap()
    var listed: [(key: UInt32, value: UInt32)] = []
    var seed: UInt64 = 0x9E37_79B9_7F4A_7C15
    for step in UInt32(0)..<6_000 {
        seed = seed &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
        let key = UInt32(truncatingIfNeeded: seed >> 40) % 97
        let at = listed.firstIndex { $0.key == key }
        if seed >> 61 < 4 {
            let previous = try map.insert(key, step)
            #expect(previous == at.map { listed[$0].value })
            if let at { listed[at].value = step } else { listed.append((key, step)) }
        } else {
            #expect(try map.remove(key) == at.map { listed[$0].value })
            if let at { listed.remove(at: at) }
        }
        if step % 500 == 0 { try map.shrinkToFit() }
        #expect(map.len == Swift.UInt(listed.count))
    }
    #expect(map.entries.map(\.key) == listed.map(\.key))
    #expect(map.entries.map(\.value) == listed.map(\.value))
}

@Test(.stdLocations) func aHashThatPanicsLeavesAMapOfRandomStateAsItWas() throws {
    let table = try RawTable<UInt32>.withCapacity(3, .wide, 8, inInsertionOrder: true)
    // Items of one hash are asked for in the order they were inserted.
    for item in [UInt32(3), 1, 2] { table.insertNoGrow(1, item) }
    var asked: [UInt32] = []
    _ = try table.find(1) { (item: UInt32) in
        asked.append(item)
        return item == 2
    }
    #expect(asked == [3, 1, 2])
    let failed = panicked { () throws(Panic) in
        try table.reserve(1, { (item: UInt32) throws(Panic) -> UInt64 in
            if item == 1 { try Panics.raise("hash", at: StdLocations.current.collections.hashTableCapacityOverflow) }
            return 1
        })
    }
    #expect(failed != nil)
    #expect(table.capacity == 3)
    #expect(table.fullIndices().map(table.item) == [3, 1, 2])
}
