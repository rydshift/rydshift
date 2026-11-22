import Testing

@testable import RydshiftMirror

/// What was dropped, in order; the drop of `fused` panics once it is written down.
private final class Dropped {
    var log: [Int32] = []
    var fused: Int32? = nil

    func drop(_ value: Int32) throws(Panic) {
        log.append(value)
        if value == fused { try Panics.raise("drop of \(value)", at: testPanicLocation) }
    }

    var entries: EntryDrops<Int32, Int32> {
        EntryDrops(
            key: { (key: Int32) throws(Panic) in try self.drop(key) },
            value: { (value: Int32) throws(Panic) in try self.drop(value) })
    }
}

nonisolated(unsafe) private var heapCloneDrops: [Int32] = []

private enum HeapClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if value == 2 { try Panics.raise("clone of 2", at: testPanicLocation) }
        return -value
    }
}

private enum HeapGlue: DropGlue {
    typealias Value = Int32

    static func drop(_ value: Int32) throws(Panic) { heapCloneDrops.append(value) }
}

private func tree(_ dropped: Dropped, _ keys: ClosedRange<Int32>) throws(Panic) -> BTreeMap<Int32, Int32> {
    let map = BTreeMap<Int32, Int32>.new(Ordered<Int32>.self, dropped.entries)
    for key in keys { _ = try map.insert(key, key * 100) }
    return map
}

@Test(.stdLocations) func aTreeDropsItsPairsAndGoesOnPastOneThatPanics() throws {
    let dropped = Dropped()
    try tree(dropped, 1...3).drop()
    #expect(dropped.log == [1, 100, 2, 200, 3, 300])
    let fused = Dropped()
    fused.fused = 2
    let map = try tree(fused, 1...3)
    #expect(panicked { () throws(Panic) in try map.drop() } == "drop of 2")
    #expect(fused.log == [1, 100, 2, 200, 3, 300])
}

@Test(.stdLocations) func aTreeGivenUpDropsWhatItsIteratorStillHolds() throws {
    let dropped = Dropped()
    let pairs = try tree(dropped, 1...3).intoIter()
    #expect(try pairs.next()?.0 == 1)
    try pairs.drop()
    #expect(dropped.log == [2, 200, 3, 300])
}

@Test(.stdLocations) func aVacantEntryDropsItsKeyUnusedOrAsItsValuePanics() throws {
    let dropped = Dropped()
    let map = try tree(dropped, 1...1)
    try map.entry(5).drop()
    #expect(dropped.log == [5])
    let made = panicked { () throws(Panic) in
        _ = try map.entry(6).orInsertWith { () throws(Panic) -> Int32 in try Panics.raise("no value", at: testPanicLocation) }
    }
    #expect(made == "no value")
    #expect(dropped.log == [5, 6])
    try map.entry(1).drop()
    #expect(dropped.log == [5, 6, 1])
}

@Test(.stdLocations) func aDequeDropsWhatItCutsFrontToBack() throws {
    let dropped = Dropped()
    let deque = VecDeque<Int32>(elements: [2, 3, 4], head: 0, growth: VecGrowth(size: 4, align: 4), cap: 3)
    try deque.pushFront(1)
    try deque.truncate(2) { (value: Int32) throws(Panic) in try dropped.drop(value) }
    #expect(dropped.log == [3, 4])
    try deque.retain({ (value: Int32) throws(Panic) in value == 2 }) { (value: Int32) throws(Panic) in
        try dropped.drop(value)
    }
    #expect(dropped.log == [3, 4, 1])
    #expect(deque.elements == [2])
    try deque.clear { (value: Int32) throws(Panic) in try dropped.drop(value) }
    #expect(dropped.log == [3, 4, 1, 2])
}

@Test(.stdLocations) func aHeapDropsWhatItRemoves() throws {
    let dropped = Dropped()
    let drop = { (value: Int32) throws(Panic) in try dropped.drop(value) }
    let heap = try BinaryHeap<Int32>.from(Elements([3, 1, 4, 1, 5], .sequential), Ordered<Int32>.self, VecGrowth(size: 4, align: 4), drop)
    try heap.retain({ (value: Int32) throws(Panic) in value != 1 }, drop)
    #expect(dropped.log == [1, 1])
    #expect(try heap.pop(drop) == 5)
    try heap.clear(drop)
    #expect(dropped.log == [1, 1, 4, 3])
}

/// The clones a panicking clone already made, which both tests log into one list: serialized so
/// that neither reads what the other dropped.
@Suite(.serialized) struct HeapCloneDropTests {
    @Test(.stdLocations) func aHeapClonePanicDropsTheClonesAlreadyMade() throws {
        let heap = try BinaryHeap<Int32>.from(
            Elements([1, 2, 3], .sequential), Ordered<Int32>.self,
            VecGrowth(size: 4, align: 4))
        heapCloneDrops = []
        #expect(
            panicked {
                () throws(Panic) in
                _ = try BinaryHeap<Int32>.Clone<HeapClone, HeapGlue>.clone(
                    heap, at: testPanicLocation)
            } == "clone of 2")
        #expect(heapCloneDrops == [-3])
    }

    @Test(.stdLocations) func aTupleWitnessClonePanicDropsTheClonesAlreadyMade() throws {
        typealias Cloning = TupleClone3<
            HeapClone, HeapClone, HeapClone, HeapGlue, HeapGlue>
        heapCloneDrops = []
        #expect(
            panicked {
                () throws(Panic) in
                _ = try Cloning.clone((1, 3, 2), at: testPanicLocation)
            } == "clone of 2")
        #expect(heapCloneDrops == [-3, -1])
    }
}

@Test(.stdLocations) func aDrainChecksItsRangeAsSliceRangeDoes() throws {
    let values = Vec<Int32>(elements: [1, 2, 3, 4, 5])
    let drained = try values.drain(RustRange<Swift.UInt>(1, 3)).collectVec()
    #expect(drained.elements == [2, 3])
    #expect(values.elements == [1, 4, 5])
    #expect(panicked { () throws(Panic) in _ = try values.drain(RustRange<Swift.UInt>(4, 2)) }
        == "range start index 4 out of range for slice of length 3")
    #expect(panicked { () throws(Panic) in _ = try values.drain(RustRangeInclusive<Swift.UInt>(0, 3)) }
        == "range end index 3 out of range for slice of length 3")
    #expect(panicked { () throws(Panic) in _ = try values.drain(RustRange<Swift.UInt>(2, 1)) }
        == "slice index starts at 2 but ends at 1")
    let text = RustString(Str("héllo"))
    #expect(panicked { () throws(Panic) in _ = try text.drain(RustRange<Swift.UInt>(2, 3), at: testPanicLocation) }
        == "assertion failed: self.is_char_boundary(start)")
    let taken = try text.drain(RustRange<Swift.UInt>(1, 3), at: testPanicLocation).collectVec()
    #expect(taken.elements == ["é"])
    #expect(text.bytes == Array("hllo".utf8))
}

@Test(.stdLocations) func linesEndAtEachNewlineAndDropACarriageReturnBeforeOne() throws {
    let lines = try Str("one\r\ntwo\n\nthree\r").lines().collectVec().elements
    #expect(lines == [Str("one"), Str("two"), Str(""), Str("three\r")])
    #expect(try Str("").lines().collectVec().elements.isEmpty)
    #expect(try Str("end\n").lines().collectVec().elements == [Str("end")])
}

@Test(.stdLocations) func aReverseOrdersTheOtherWay() throws {
    typealias Reversed = Reverse<Int32>.Ord<Ordered<Int32>>
    #expect(try Reversed.cmp(Reverse(1), Reverse(2)) == .Greater)
    #expect(try Reversed.Comparing.lt(Reverse(2), Reverse(1), at: testPanicLocation))
    #expect(try Reversed.max(Reverse(1), Reverse(2))._0 == 1)
}
