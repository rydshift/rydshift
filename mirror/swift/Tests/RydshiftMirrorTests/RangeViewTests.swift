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

@Test func aRangeViewAsksItsEndsWhenTheyAreRead() throws {
    let asked = Box<[Swift.String]>([])
    let view = RangeView<Swift.UInt>(asked, NotedEnds.self)
    #expect(asked.value.isEmpty)
    let values = Vec<Int32>(elements: [1, 2, 3, 4])
    let drained = try values.drain(view).collectVec()
    #expect(drained.elements == [2, 3])
    #expect(asked.value == ["start", "end"])
    #expect(try RangeView<Swift.UInt>.RangeBounds.endBound(view).isExcluded)
}

@Test func aPairOfBoundsDrainsAsSliceRangeChecksIt() throws {
    let values = Vec<Int32>(elements: [10, 20, 30, 40, 50])
    let pair: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Excluded(0), .Included(2))
    let drained = try values.drain(RangeView<Swift.UInt>(pair, PairRangeBounds<Swift.UInt>.self)).collectVec()
    #expect(drained.elements == [20, 30])
    let past: (Bound<Swift.UInt>, Bound<Swift.UInt>) = (.Included(7), .Included(4))
    #expect(panicked { () throws(Panic) in _ = try values.drain(RangeView<Swift.UInt>(past, PairRangeBounds<Swift.UInt>.self)) }
        == "range end index 4 out of range for slice of length 3")
}
