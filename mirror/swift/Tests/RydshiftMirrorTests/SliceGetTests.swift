import Testing

@testable import RydshiftMirror

/// The elements `get` gives, as an array Swift compares, or none.
private func got(_ slice: ArraySlice<Int32>?) -> [Int32]? {
    slice.map { (elements: ArraySlice<Int32>) in Array(elements) }
}

@Test func aSliceGivesWhatARangeNamesOrNothingWhereIndexingPanics() throws {
    let values: ArraySlice<Int32> = [9, 1, 2, 3, 4, 5][1...]
    #expect(got(Slices<Int32>.getRange(values, 1, 3)) == [2, 3])
    #expect(got(Slices<Int32>.getRange(values, 3, 1)) == nil)
    #expect(got(Slices<Int32>.getRange(values, 7, 9)) == nil)
    #expect(got(Slices<Int32>.getFrom(values, 5)) == [])
    #expect(got(Slices<Int32>.getFrom(values, 6)) == nil)
    #expect(got(Slices<Int32>.getTo(values, 2)) == [1, 2])
    #expect(got(Slices<Int32>.getThrough(values, 0, 4)) == [1, 2, 3, 4, 5])
    #expect(got(Slices<Int32>.getThrough(values, 0, 5)) == nil)
    #expect(got(Slices<Int32>.getThrough(values, 0, Swift.UInt.max)) == nil)
    #expect(got(Slices<Int32>.getWithin(values, RustRange(1, 2))) == [2])
    let spent = RustRangeInclusive<Swift.UInt>(1, 2)
    _ = try spent.next()
    _ = try spent.next()
    #expect(got(Slices<Int32>.getInclusive(values, spent)) == [])
    #expect(got(Slices<Int32>.getBounded(values, .Included(4), .Unbounded)) == [5])
    #expect(got(Slices<Int32>.getBounded(values, .Excluded(4), .Excluded(9))) == nil)
    #expect(got(Slices<Int32>.getBounded(values, .Excluded(0), .Included(2))) == [2, 3])
}

@Test func aSliceSplitsAtAPositionAsFarAsItsEnd() throws {
    let values: ArraySlice<Int32> = [1, 2, 3]
    let (front, back) = try Slices<Int32>.splitAt(values, 1)
    #expect(Array(front) == [1] && Array(back) == [2, 3])
    let (all, none) = try Slices<Int32>.splitAt(values, 3)
    #expect(Array(all) == [1, 2, 3] && none.isEmpty)
    #expect(panicMessage { () throws(Panic) in _ = try Slices<Int32>.splitAt(values, 4) } == "mid > len")
}

@Test func exactChunksLeaveTheRemainderOut() throws {
    let values: ArraySlice<Int32> = [1, 2, 3, 4, 5, 6, 7]
    #expect(try hinted(try Slices<Int32>.chunksExact(values, 3)) == [2, 2])
    #expect(chunked(try taken(try Slices<Int32>.chunksExact(values, 3))) == [[1, 2, 3], [4, 5, 6]])
    let chunks = try Slices<Int32>.chunksExact(values, 2)
    #expect(try chunks.nextBack().map(listed) == [5, 6])
    #expect(try chunks.nth(1).map(listed) == [3, 4])
    #expect(try chunks.nthBack(0) == nil)
    #expect(try Slices<Int32>.chunksExact(values, 2).last().map(listed) == [5, 6])
    #expect(try Slices<Int32>.chunksExact(values, 8).count() == 0)
    #expect(
        panicMessage { () throws(Panic) in _ = try Slices<Int32>.chunksExact(values, 0) }
            == "chunk size must be non-zero")
}

@Test func aMutableSliceRotatesInPlace() throws {
    let vector = Vec<Int32>(elements: [0, 1, 2, 3, 4, 5])
    let slice = try MutSlice(vector: vector).range(1, 6)
    try slice.rotateLeft(2)
    #expect(vector.elements == [0, 3, 4, 5, 1, 2])
    try slice.rotateLeft(5)
    #expect(vector.elements == [0, 3, 4, 5, 1, 2])
    #expect(
        panicMessage { () throws(Panic) in try slice.rotateLeft(6) }
            == "assertion failed: mid <= self.len()")
}
