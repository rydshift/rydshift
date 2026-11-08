import Testing

@testable import RydshiftMirror

/// A range that notes each end it is asked.
private enum NotedEnds: RangeBoundsWitness {
    typealias Value = Box<[Swift.String]>
    typealias Bounded = Swift.UInt

    static func startBound(_ range: Box<[Swift.String]>) throws(Panic) -> Bound<Swift.UInt> {
        range.value.append("start")
        return .Included(1)
    }

    static func endBound(_ range: Box<[Swift.String]>) throws(Panic) -> Bound<Swift.UInt> {
        range.value.append("end")
        return .Excluded(3)
    }
}

@Test(.stdLocations) func aRangeViewAsksItsEndsWhenTheyAreRead() throws {
    let asked = Box<[Swift.String]>([])
    let view = RangeView<Swift.UInt>(asked, NotedEnds.self)
    #expect(asked.value.isEmpty)
    let values = Vec<Int32>(elements: [1, 2, 3, 4])
    let drained = try values.drain(view).collectVec()
    #expect(drained.elements == [2, 3])
    #expect(asked.value == ["start", "end"])
    #expect(try RangeView<Swift.UInt>.RangeBounds.endBound(view).isExcluded)
}

@Test(.stdLocations) func bothBoundsDropTheirRangeBeforeTheyAreUsed() throws {
    let asked = Box<[Swift.String]>([])
    let drop = { (_: Box<[Swift.String]>) throws(Panic) in asked.value.append("drop") }
    let bounds = try RangeView<Swift.UInt>(asked, NotedEnds.self, drop).bounds()
    #expect(bounds.0.isIncluded)
    #expect(bounds.1.isExcluded)
    #expect(asked.value == ["start", "end", "drop"])
}

@Test(.stdLocations) func aPairOfBoundsDrainsAsSliceRangeChecksIt() throws {
    let values = Vec<Int32>(elements: [10, 20, 30, 40, 50])
    let pair: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Excluded(0), .Included(2))
    let drained = try values.drain(RangeView<Swift.UInt>(pair, PairRangeBounds<Swift.UInt>.self)).collectVec()
    #expect(drained.elements == [20, 30])
    let past: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Included(7), .Included(4))
    #expect(panicked { () throws(Panic) in _ = try values.drain(RangeView<Swift.UInt>(past, PairRangeBounds<Swift.UInt>.self)) }
        == "range end index 4 out of range for slice of length 3")
}

/// Notes when the range is dropped, among what the panic hook notes.
private final class RangeDrops {
    var noted: [Swift.String] = []
}

@Test(.stdLocations) func aRangeWithGlueIsDroppedOnceItsEndsAreChecked() throws {
    let drops = RangeDrops()
    let values = Vec<Int32>(elements: [10, 20, 30])
    let held: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Included(1), .Excluded(2))
    let drop = { (_: (Bound<Swift.UInt>, Bound<Swift.UInt>)) throws(Panic) in drops.noted.append("drop") }
    let drained = try values.drain(RangeView<Swift.UInt>(held, PairRangeBounds<Swift.UInt>.self, drop))
        .collectVec()
    #expect(drained.elements == [20])
    #expect(drops.noted == ["drop"])
    let past: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Included(1), .Excluded(9))
    let message = panicked { () throws(Panic) in
        _ = try values.drain(RangeView<Swift.UInt>(past, PairRangeBounds<Swift.UInt>.self, drop))
    }
    #expect(message == "range end index 9 out of range for slice of length 2")
    #expect(drops.noted == ["drop", "drop"])
}
