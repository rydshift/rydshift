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
    let values = Vec(elements: [Int32(1), 2, 3, 4], growth: VecGrowth(size: 4, align: 4))
    let removed = try values.splice(RustRange<Swift.UInt>(1, 3), { () throws(Panic) -> Iter<Int32> in
        Elements([7, 8, 9], .sequential)
    })
    #expect(try taken(removed) == [2, 3])
    #expect(values.elements == [1, 4])
    try removed.drop()
    #expect(values.elements == [1, 7, 8, 9, 4])
    #expect(values.capacity == 8)
    #expect(panicMessage { () throws(Panic) in
        _ = try values.splice(RustRange<Swift.UInt>(4, 9), { () throws(Panic) -> Iter<Int32> in
            Elements([], .sequential)
        })
    } != nil)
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

@Test(.stdLocations) func exactMutableChunksWriteThroughAndOmitTheShortTail() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4, 5])
    let chunks = try MutSlice(vector: values).chunksExactMut(2, at: testPanicLocation)
    #expect(try chunks.len() == 2)
    let back = try chunks.nextBack()
    back?.place(0).value = 9
    let front = try chunks.next()
    front?.place(1).value = 8
    #expect(try chunks.next() == nil)
    #expect(values.elements == [1, 8, 9, 4, 5])
    #expect(
        panicMessage { () throws(Panic) in
            _ = try MutSlice(vector: values).chunksExactMut(0, at: testPanicLocation)
        } == "chunk size must be non-zero")
}

/// A clone that panics on 3.
enum FragileClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if value == 3 { try Panics.raise("clone of 3", at: testPanicLocation) }
        return value
    }
}

enum ChangedClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        value + 100
    }

    static func cloneFrom(
        _ value: inout Int32, _ source: Int32, at location: Location
    ) throws(Panic) {
        value = source + 10
    }
}

@Test(.stdLocations) func fillUsesCloneFromUntilTheLastElement() throws {
    let defaulted = Vec(elements: [Int32(1), 2, 3])
    try MutSlice(vector: defaulted).fillCloned(5, Integer<Int32>.Clone.self)
    #expect(defaulted.elements == [5, 5, 5])

    let changed = Vec(elements: [Int32(1), 2, 3])
    try MutSlice(vector: changed).fillFrom(5, ChangedClone.self)
    #expect(changed.elements == [15, 15, 5])

    var dropped: [Int32] = []
    let empty = Vec<Int32>()
    try MutSlice(vector: empty).fillCloned(7, Integer<Int32>.Clone.self) {
        (value: Int32) throws(Panic) in dropped.append(value)
    }
    #expect(dropped == [7])

    let failing = Vec(elements: [Int32(1), 2])
    let message = panicMessage { () throws(Panic) in
        try MutSlice(vector: failing).fillCloned(3, FragileClone.self) {
            (value: Int32) throws(Panic) in dropped.append(value)
        }
    }
    #expect(message == "clone of 3")
    #expect(failing.elements == [1, 2])
    #expect(dropped == [7, 3])
}

@Test(.stdLocations) func mutableGetAndCloneFromSliceKeepTheirViewsAndCloneOrder() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4])
    let slice = MutSlice(vector: values)
    let middle = try #require(slice.getRange(1, 3))
    middle[0] = 8
    #expect(values.elements == [1, 8, 3, 4])
    #expect(slice.getRange(3, 2) == nil)
    #expect(slice.getThrough(0, 4) == nil)

    try middle.cloneFromSlice([5, 6], ChangedClone.self, at: testPanicLocation)
    #expect(values.elements == [1, 15, 16, 4])
    try middle.cloneFromSliceCloned([7, 9], Integer<Int32>.Clone.self, at: testPanicLocation)
    #expect(values.elements == [1, 7, 9, 4])
    #expect(
        panicMessage {
            () throws(Panic) in
            try middle.cloneFromSlice([1], ChangedClone.self, at: testPanicLocation)
        } == "destination and source slices have different lengths")
}

@Test(.stdLocations) func concatClonesEachPartAndDropsTheClonesAsOnePanics() throws {
    let parts: ArraySlice<Vec<Int32>> = [Vec(elements: [1]), Vec(elements: [2, 4])]
    #expect(try Slices<Vec<Int32>>.concat(parts, Integer<Int32>.Clone.self, .unknown).elements == [1, 2, 4])
    #expect(
        try Slices<Vec<Int32>>.concatBorrowed(
            parts, Vec<Int32>.AsSlice.self, Integer<Int32>.Clone.self, .unknown
        ).elements == [1, 2, 4])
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

@Test(.stdLocations) func exactRunsHeldAsTheirIteratorGiveWhatTheyLeaveOver() throws {
    let values = Vec(elements: [Int32(1), 2, 3, 4, 5])
    let lent: Iter<MutSlice<Int32>> = try MutSlice(vector: values).chunksExactMut(2, at: testPanicLocation)
    let leftOver = lent.chunksIntoRemainder()
    leftOver.place(0).value = 7
    #expect(values.elements == [1, 2, 3, 4, 7])
    let shared: Iter<ArraySlice<Int32>> = try Slices<Int32>.chunksExact([1, 2, 3, 4, 5], 2, at: testPanicLocation)
    #expect(Array(shared.chunksRemainder()) == [5])
    let backward: Iter<ArraySlice<Int32>> = try Slices<Int32>.rchunksExact([1, 2, 3, 4, 5], 2, at: testPanicLocation)
    #expect(Array(backward.chunksRemainder()) == [1])
}
