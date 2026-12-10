import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aPanicOfRetainLeavesWhatItHadNotTested() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4, 5])
    _ = panicMessage { () throws(Panic) in
        try values.retain { (value: Int32) throws(Panic) in
            if value == 4 { try Panics.raise("keep", at: testPanicLocation) }
            return value != 2
        }
    }
    #expect(values.elements == [1, 3, 4, 5])
    let changed = Vec(elements: [Int32(1), 2, 3])
    try changed.retainMut { (value: MutRef<Int32>) throws(Panic) in
        value.value *= 10
        return value.value != 20
    }
    #expect(changed.elements == [10, 30])
}

/// Equal where the values are, but panicking when the first is 3.
enum PanickingEq: PartialEqWitness {
    typealias Value = Int32
    typealias Other = Int32

    static func eq(_ value: Int32, _ other: Int32, at location: Location) throws(Panic) -> Swift.Bool {
        if value == 3 { try Panics.raise("eq", at: testPanicLocation) }
        return value == other
    }
}

@Test(.stdLocations) func aPanicOfDedupLeavesWhatItHadNotCompared() throws {
    let values = Vec(elements: [Int32(1), 1, 2, 2, 3, 4])
    _ = panicMessage { () throws(Panic) in try values.dedup(PanickingEq.self) }
    #expect(values.elements == [1, 2, 3, 4])
    let pairs = Vec(elements: [(Int32(1), "a"), (1, "b"), (2, "c")])
    try pairs.dedupByKey({ (pair: MutRef<(Int32, Swift.String)>) throws(Panic) in pair.value.0 }, Integer<Int32>.PartialEq.self)
    #expect(pairs.elements.map { value in value.1 } == ["a", "c"])
    let nested = Vec(elements: [Vec(elements: [Int32(1)]), Vec(elements: [2]), Vec(elements: [3, 4])])
    try nested.dedupByKeyValue({ (value: Vec<Int32>) throws(Panic) in
        try value.push(9)
        return value.len
    }, Integer<Swift.UInt>.PartialEq.self)
    #expect(nested.elements.map(\.elements) == [[1, 9, 9]])
}

@Test(.stdLocations) func aChoiceTakesTheValueRustsDoes() throws {
    #expect(try Cmp.maxByKey(Int32(-3), 2, { (value: Int32) throws(Panic) in abs(value) }, Integer<Int32>.PartialOrd.self) == -3)
    #expect(try Cmp.minBy(Int32(1), 1, { (left: Int32, right: Int32) throws(Panic) in Ordering.of(left, right) }) == 1)
    let present: RustResult<Int32, Swift.String>? = .ok(3)
    #expect(present.transpose() == .ok(3))
    let absent: RustResult<Int32?, Swift.String> = .ok(nil)
    #expect(absent.transpose() == nil)
}

/// A drop that records each value, and panics on `failing`.
private final class RemovedDrops {
    var dropped: [Int32] = []
    let failing: Int32?

    init(failing: Int32? = nil) {
        self.failing = failing
    }

    func drop(_ value: Int32) throws(Panic) {
        dropped.append(value)
        if value == failing { try Panics.raise("drop \(value)", at: testPanicLocation) }
    }
}

@Test(.stdLocations) func retainAndDedupDropWhatTheyRemoveAsTheyRemoveIt() throws {
    let log = RemovedDrops()
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    try values.retain({ (value: Int32) throws(Panic) in value % 2 == 1 }, log.drop)
    #expect(values.elements == [1, 3])
    #expect(log.dropped == [2, 4])
    let repeated = Vec(elements: [Int32(5), 5, 6, 6, 6])
    try repeated.dedup(Integer<Int32>.PartialEq.self, log.drop)
    #expect(repeated.elements == [5, 6])
    #expect(log.dropped == [2, 4, 5, 6, 6])
}

@Test(.stdLocations) func aDropThatPanicsInRetainLeavesWhatWasNotTested() throws {
    let log = RemovedDrops(failing: 2)
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    _ = panicMessage { () throws(Panic) in
        try values.retain({ (value: Int32) throws(Panic) in value != 2 && value != 4 }, log.drop)
    }
    #expect(values.elements == [1, 3, 4])
    #expect(log.dropped == [2])
}

@Test(.stdLocations) func truncateDropsTheCutInOrderPastAPanic() throws {
    let log = RemovedDrops(failing: 3)
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    _ = panicMessage { () throws(Panic) in try values.truncate(1, log.drop) }
    #expect(values.elements == [1])
    #expect(log.dropped == [2, 3, 4])
    try values.clear(log.drop)
    #expect(values.elements.isEmpty)
    #expect(log.dropped == [2, 3, 4, 1])
}
