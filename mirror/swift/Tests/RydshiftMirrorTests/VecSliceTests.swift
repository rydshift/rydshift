import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func swapRemoveAndSplitOffPanicAsRustsDo() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    #expect(try values.swapRemove(0) == 1)
    #expect(values.elements == [4, 2, 3])
    #expect(try values.swapRemove(2) == 3)
    #expect(values.elements == [4, 2])
    #expect(panicMessage { () throws(Panic) in _ = try values.swapRemove(2) } == "swap_remove index (is 2) should be < len (is 2)")
    let longer = Vec(elements: [Int32(1), 2, 3])
    #expect(try longer.splitOff(1, at: testPanicLocation).elements == [2, 3])
    #expect(longer.elements == [1])
    #expect(try longer.splitOff(1, at: testPanicLocation).elements.isEmpty)
    #expect(panicMessage { () throws(Panic) in _ = try longer.splitOff(2, at: testPanicLocation) } == "`at` split index (is 2) should be <= len (is 1)")
}

@Test(.stdLocations) func dedupByHandsTheLaterElementFirst() throws {
    let values = Vec(elements: [Int32(1), 11, 2, 12, 22])
    var seen: [[Int32]] = []
    try values.dedupBy { (current: MutRef<Int32>, previous: MutRef<Int32>) throws(Panic) in
        seen.append([current.value, previous.value])
        return current.value % 10 == previous.value % 10
    }
    #expect(values.elements == [1, 2])
    #expect(seen == [[11, 1], [2, 1], [12, 2], [22, 2]])
}

@Test(.stdLocations) func spliceGivesUpTheRangeAndPutsTheReplacementsIn() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    let removed = try values.splice(RustRange<Swift.UInt>(1, 3), [7, 8, 9])
    #expect(try taken(removed) == [2, 3])
    #expect(values.elements == [1, 7, 8, 9, 4])
    #expect(panicMessage { () throws(Panic) in _ = try values.splice(RustRange<Swift.UInt>(4, 9), []) } != nil)
}

/// Each chunk as an array Swift compares.
func chunked(_ chunks: [ArraySlice<Int32>]) -> [[Int32]] {
    chunks.map(listed)
}

@Test(.stdLocations) func chunksStepFromEitherEnd() throws {
    let values: ArraySlice<Int32> = [1, 2, 3, 4, 5]
    #expect(chunked(try taken(try Slices<Int32>.chunks(values, 2, at: testPanicLocation))) == [[1, 2], [3, 4], [5]])
    #expect(try hinted(try Slices<Int32>.chunks(values, 2, at: testPanicLocation)) == [3, 3])
    #expect(try hinted(try Slices<Int32>.chunks(values[0..<0], 2, at: testPanicLocation)) == [0, 0])
    #expect(try Slices<Int32>.chunks(values, 2, at: testPanicLocation).last().map(listed) == [5])
    let chunks = try Slices<Int32>.chunks(values, 2, at: testPanicLocation)
    #expect(try chunks.nextBack().map(listed) == [5])
    #expect(try chunks.nth(1).map(listed) == [3, 4])
    #expect(try chunks.next() == nil)
    let back = try Slices<Int32>.chunks(values, 2, at: testPanicLocation)
    #expect(try back.nthBack(1).map(listed) == [3, 4])
    #expect(listed(try back.item(at: 0)) == [1, 2])
    #expect(try back.nth(Swift.UInt.max) == nil)
    #expect(panicMessage { () throws(Panic) in _ = try Slices<Int32>.chunks(values, 0, at: testPanicLocation) } == "chunk size must be non-zero")
}

/// A clone that panics on 3.
enum FragileClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if value == 3 { try Panics.raise("clone of 3", at: testPanicLocation) }
        return value
    }
}

@Test(.stdLocations) func concatClonesEachPartAndDropsTheClonesAsOnePanics() throws {
    let parts: ArraySlice<Vec<Int32>> = [Vec(elements: [1]), Vec(elements: [2, 4])]
    #expect(try Slices<Vec<Int32>>.concat(parts, Integer<Int32>.Clone.self, .unknown).elements == [1, 2, 4])
    let failing: ArraySlice<[Int32]> = [[1], [2, 3]]
    var dropped: [Int32] = []
    let message = panicMessage { () throws(Panic) in
        _ = try Slices<[Int32]>.concat(failing, FragileClone.self, .unknown) { (value: Int32) throws(Panic) in dropped.append(value) }
    }
    #expect(message == "clone of 3")
    #expect(dropped == [1, 2])
    #expect(try Str.concat([Str("a"), Str("bc")]).bytes == Array("abc".utf8))
}

@Test(.stdLocations) func thenWithRunsOnlyWhereEqual() throws {
    var runs = 0
    let next = { () throws(Panic) -> Ordering in
        runs += 1
        return .Less
    }
    #expect(try Ordering.Greater.thenWith(next) == .Greater)
    #expect(try Ordering.Equal.thenWith(next) == .Less)
    #expect(runs == 1)
}

@Test(.stdLocations) func aCachedSortDropsTheKeysItMade() throws {
    let narrow = SortLayout(size: 8, copy: false, freeze: true)
    let wide = SortLayout(size: 16, copy: false, freeze: true)
    var values: [Int32] = [3, 1, 2]
    var dropped: [Int32] = []
    let dropKey = { (key: Int32) throws(Panic) in dropped.append(key) }
    try Sorts.sortByCachedKey(&values, { (value: Int32) throws(Panic) in value }, Integer<Int32>.PartialOrd.self, narrow, wide, dropKey)
    #expect(values == [1, 2, 3])
    #expect(dropped == [1, 2, 3])
    var failing: [Int32] = [4, 2, 9, 1]
    dropped = []
    let message = panicMessage { () throws(Panic) in
        try Sorts.sortByCachedKey(&failing, { (value: Int32) throws(Panic) in
            if value == 9 { try Panics.raise("no key for 9", at: testPanicLocation) }
            return value
        }, Integer<Int32>.PartialOrd.self, narrow, wide, dropKey)
    }
    #expect(message == "no key for 9")
    #expect(dropped == [4, 2])
    #expect(failing == [4, 2, 9, 1])
}
