import Testing

@testable import RydshiftMirror

// A closure that tracks its caller, handed to a function of the library that calls it from more
// than one of its lines, is handed a site at each call, never the library call the runtime cannot
// place.

/// Counts the calls of a located closure that were handed a site the runtime placed.
final class SiteCount {
    var sited = 0

    func record(_ caller: Location, _ traitCaller: Location) {
        if caller == testPanicLocation && traitCaller == testPanicLocation { sited += 1 }
    }
}

@Test(.stdLocations) func eachAdapterHandsItsLocatedClosureASite() throws {
    let count = SiteCount()
    let even = { (value: Int32, caller: Location, traitCaller: Location) throws(Panic) -> Swift.Bool in
        count.record(caller, traitCaller)
        return value % 2 == 0
    }
    #expect(try taken(Elements<Int32>([1, 2, 3, 4], .coercible).filter(even)) == [2, 4])
    #expect(count.sited == 4)
    #expect(try taken(Elements<Int32>([1, 2, 3], .coercible).takeWhile(even)) == [])
    #expect(try taken(Elements<Int32>([2, 3], .coercible).skipWhile(even)) == [3])
    #expect(count.sited == 7)
    let filtered = Elements<Int32>([1, 2, 3, 4], .coercible).filter(even)
    #expect(try filtered.fold(0) { (sum: Int32, value: Int32) throws(Panic) in sum + value } == 6)
    #expect(count.sited == 11)
}

@Test(.stdLocations) func aCloneOfAnAdapterKeepsItsLocatedClosure() throws {
    let count = SiteCount()
    let filtered = Elements<Int32>([1, 2], .coercible).filter { (value: Int32, caller: Location, traitCaller: Location) throws(Panic) in
        count.record(caller, traitCaller)
        return value > 1
    }
    let copy = try FilterIter<Int32>.Clone<IterClone<Int32, Elements<Int32>.Clone>>.clone(filtered, at: testPanicLocation)
    #expect(try taken(copy) == [2])
    #expect(count.sited == 2)
}

@Test(.stdLocations) func aLocatedFolderIsHandedASiteByEachFold() throws {
    let count = SiteCount()
    let add = { (sum: Int32, value: Int32, caller: Location, traitCaller: Location) throws(Panic) -> Int32 in
        count.record(caller, traitCaller)
        return sum + value
    }
    let chained = Elements<Int32>([1], .coercible).chain(Elements<Int32>([2, 3], .coercible))
    #expect(try chained.fold(0, add) == 6)
    #expect(try Elements<Int32>([4, 5], .coercible).rfold(0, add) == 9)
    #expect(try Elements<Int32>([1, 2], .coercible).reduce(add) == 3)
    #expect(count.sited == 6)
}

@Test(.stdLocations) func searchesAndRemovalsHandTheirLocatedClosuresASite() throws {
    let count = SiteCount()
    let found = try Slices<Int32>.binarySearchBy([1, 2, 3][...]) {
        (value: Int32, caller: Location, traitCaller: Location) throws(Panic) -> Ordering in
        count.record(caller, traitCaller)
        return value < 2 ? .Less : value > 2 ? .Greater : .Equal
    }
    #expect(found == .ok(1))
    #expect(count.sited == 3)
    let values = Vec<Int32>(elements: [1, 1, 2])
    try values.dedupBy { (current: MutRef<Int32>, previous: MutRef<Int32>, caller: Location, traitCaller: Location) throws(Panic) in
        count.record(caller, traitCaller)
        return current.value == previous.value
    }
    #expect(values.elements == [1, 2])
    #expect(count.sited == 5)
    let deque = VecDeque<Int32>(elements: [1, 2, 3], head: 0, growth: VecGrowth(size: 4, align: 4), cap: 3)
    try deque.retainMut { (value: MutRef<Int32>, caller: Location, traitCaller: Location) throws(Panic) in
        count.record(caller, traitCaller)
        return value.value != 2
    }
    #expect(Array(deque.asSlices().0) + Array(deque.asSlices().1) == [1, 3])
    #expect(count.sited == 8)
}

@Test(.stdLocations) func aSplitAndRepeatWithHandTheirLocatedClosuresASite() throws {
    let count = SiteCount()
    let pieces = Slices<Int32>.split(
        [1, 0, 2][...],
        sitedPredicate({ (value: Int32, caller: Location, traitCaller: Location) throws(Panic) in
            count.record(caller, traitCaller)
            return value == 0
        }))
    #expect(try taken(pieces).map { (piece: ArraySlice<Int32>) in Array(piece) } == [[1], [2]])
    #expect(count.sited == 3)
    let repeated = RepeatWith { (caller: Location, traitCaller: Location) throws(Panic) -> Int32 in
        count.record(caller, traitCaller)
        return 7
    }
    #expect(try repeated.next() == 7)
    #expect(count.sited == 4)
}
