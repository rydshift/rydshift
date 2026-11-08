import Testing

@testable import RydshiftMirror

/// A closure that counts up from `start`, made again of its count as it is then, as the back end
/// makes a closure whose clone copies what it holds.
private func counting(from start: Int32) -> RydshiftMirror.Owning<Int32> {
    var count = start
    return RydshiftMirror.Owning(
        { () throws(Panic) -> Int32 in
            count += 1
            return count
        },
        drop: nil,
        cloned: { () throws(Panic) -> RydshiftMirror.Owning<Int32> in counting(from: count) },
        copied: { () -> RydshiftMirror.Owning<Int32> in counting(from: count) })
}

@Test(.stdLocations) func aCloneOfAClosureGoesOnFromWhatItHeldWhenCloned() throws {
    let counter = counting(from: 0)
    #expect(try counter.call() == 1)
    let clone = try OwningClone<Int32>.clone(counter, at: testPanicLocation)
    #expect(try counter.call() == 2)
    #expect(try clone.call() == 2)
    #expect(try clone.call() == 3)
    #expect(try counter.call() == 3)
}

@Test(.stdLocations) func aCopyOfAClosureHoldsItsOwn() throws {
    let counter = counting(from: 5)
    let copy = counter.copied()
    #expect(try copy.call() == 6)
    #expect(try copy.call() == 7)
    #expect(try counter.call() == 6)
}

@Test(.stdLocations) func aClosureWithNothingToMakeAgainIsItsOwnCloneAndCopy() throws {
    let shared = RydshiftMirror.Owning({ () throws(Panic) -> Int32 in 7 }, drop: nil)
    #expect(try OwningClone<Int32>.clone(shared, at: testPanicLocation) === shared)
    #expect(shared.copied() === shared)
}

@Test(.stdLocations) func anAdaptedClosureCallsDropsAndIsMadeAgainThroughWhatItAdapts() throws {
    var dropped = 0
    let counter = counting(from: 0)
    let adapted = counter.adapted { (inner: RydshiftMirror.Owning<Int32>) in
        { (offset: Int32) throws(Panic) -> Int32 in try inner.call() + offset }
    }
    #expect(try adapted.call(10) == 11)
    #expect(try counter.call() == 2)
    let copy = adapted.copied()
    #expect(try copy.call(10) == 13)
    #expect(try adapted.call(10) == 13)
    let owner = RydshiftMirror.Owning({ () throws(Panic) -> Int32 in 1 }, drop: { () throws(Panic) in dropped += 1 })
    let dropping = owner.adapted { (inner: RydshiftMirror.Owning<Int32>) in
        { () throws(Panic) -> Int32 in try inner.call() }
    }
    try dropping.drop()
    try dropping.drop()
    #expect(dropped == 1)
}

@Test(.stdLocations) func anAssignedClosureTakesTheFunctionAndWhatItOwns() throws {
    var dropped = 0
    let place = RydshiftMirror.Owning({ (value: Int32) throws(Panic) -> Int32 in value }, drop: nil)
    let written = RydshiftMirror.Owning({ () throws(Panic) -> Int32 in 4 }, drop: { () throws(Panic) in dropped += 1 })
    place.assign(written) { (other: RydshiftMirror.Owning<Int32>) in
        { (value: Int32) throws(Panic) -> Int32 in try other.call() + value }
    }
    #expect(try place.call(3) == 7)
    try place.drop()
    #expect(dropped == 1)
}
