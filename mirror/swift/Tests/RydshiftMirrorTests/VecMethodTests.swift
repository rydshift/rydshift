import Testing

@testable import RydshiftMirror

@Test func aPanicOfRetainLeavesWhatItHadNotTested() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4, 5])
    _ = panicMessage { () throws(Panic) in
        try values.retain { (value: Int32) throws(Panic) in
            if value == 4 { try Panics.raise("keep") }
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

    static func eq(_ value: Int32, _ other: Int32) throws(Panic) -> Swift.Bool {
        if value == 3 { try Panics.raise("eq") }
        return value == other
    }
}

@Test func aPanicOfDedupLeavesWhatItHadNotCompared() throws {
    let values = Vec(elements: [Int32(1), 1, 2, 2, 3, 4])
    _ = panicMessage { () throws(Panic) in try values.dedup(PanickingEq.self) }
    #expect(values.elements == [1, 2, 3, 4])
    let pairs = Vec(elements: [(Int32(1), "a"), (1, "b"), (2, "c")])
    try pairs.dedupByKey({ (pair: MutRef<(Int32, Swift.String)>) throws(Panic) in pair.value.0 }, Integer<Int32>.PartialEq.self)
    #expect(pairs.elements.map { $0.1 } == ["a", "c"])
}

@Test func aChoiceTakesTheValueRustsDoes() throws {
    #expect(try Cmp.maxByKey(Int32(-3), 2, { (value: Int32) throws(Panic) in abs(value) }, Integer<Int32>.PartialOrd.self) == -3)
    #expect(try Cmp.minBy(Int32(1), 1, { (left: Int32, right: Int32) throws(Panic) in Ordering.of(left, right) }) == 1)
    let present: RustResult<Int32, Swift.String>? = .ok(3)
    #expect(present.transpose() == .ok(3))
    let absent: RustResult<Int32?, Swift.String> = .ok(nil)
    #expect(absent.transpose() == nil)
}
