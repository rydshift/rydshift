import Testing

@testable import RydshiftMirror

private let intLayout = SortLayout(size: 4, copy: true, freeze: true)

@Test func aMutableSlicesDefaultIsEmptyAndIndependent() throws {
    let original = Vec<Int32>(elements: [1, 2])
    let empty = try MutSlice<Int32>.Default.default()
    #expect(empty.count == 0)
    #expect(original.elements == [1, 2])
}

@Test(.stdLocations) func aVectorsSliceWritesItsElementsInPlace() throws {
    let vector = Vec<Int32>(elements: [1, 2, 3, 4])
    let slice = MutSlice(vector: vector)
    slice[1] = 20
    let tail = try slice.from(2, at: testPanicLocation)
    tail[0] = 30
    try tail.swap(0, 1, at: testPanicLocation)
    #expect(vector.elements == [1, 20, 4, 30])
    #expect(Array(tail.shared) == [4, 30])
    #expect(try Bounds.checked(3, slice.count, at: testPanicLocation) == 3)
}

@Test(.stdLocations) func anArraysSliceWritesThroughThePlaceItBorrows() throws {
    var array: [Int32] = [5, 6, 7]
    let slice = MutSlice(array: MutRef(get: { array }, set: { (written: [Int32]) in array = written }))
    slice.place(2).value = 70
    let (front, back) = try slice.splitAtMut(1, at: testPanicLocation)
    front[0] = 50
    back.reverse()
    #expect(array == [50, 70, 6])
    #expect(front.count == 1 && back.count == 2)
}

@Test func aBoxedSliceWritesBackToItsOwner() {
    let boxed = Box<ArraySlice<Int32>>([8, 9, 10])
    let slice = MutSlice(boxed: boxed)
    slice[0] = 80
    slice.rest(1, 0)[0] = 90
    #expect(Swift.Array(boxed.value) == [80, 90, 10])
}

@Test func aGenericSlicePlaceAndItsWindowWriteThroughEachOther() {
    var held: ArraySlice<Int32> = [1, 2, 3]
    let place = MutRef(get: { held }, set: { (written: ArraySlice<Int32>) in held = written })
    let slice = MutSlice(slice: place)
    slice[0] = 10
    var lent = slice.lent.value
    lent[lent.startIndex + 1] = 20
    slice.lent.value = lent
    #expect(Array(held) == [10, 20, 3])
}

@Test(.stdLocations) func theRestOfAnArraysPatternIsWrittenBackInItsPlace() {
    var array: [Int32] = [1, 2, 3, 4]
    let whole = MutRef(get: { array }, set: { (written: [Int32]) in array = written })
    let rest = MutSlice.arrayRest(whole, 1, 1)
    #expect(rest.value == [2, 3])
    rest.value[0] = 20
    let lent = MutSlice(array: rest)
    lent[1] = 30
    #expect(array == [1, 20, 30, 4])
}

@Test(.stdLocations) func aMutableSliceIsCheckedAsRustsIndexChecksIt() {
    let slice = MutSlice(vector: Vec<UInt8>(elements: [1, 2, 3]))
    #expect(panicMessage { () throws(Panic) in _ = try Bounds.checked(3, slice.count, at: testPanicLocation) }
        == "index out of bounds: the len is 3 but the index is 3")
    #expect(panicMessage { () throws(Panic) in try slice.swap(0, 5, at: testPanicLocation) }
        == "index out of bounds: the len is 3 but the index is 5")
    #expect(panicMessage { () throws(Panic) in _ = try slice.range(1, 5, at: testPanicLocation) }
        == "range end index 5 out of range for slice of length 3")
    #expect(panicMessage { () throws(Panic) in _ = try slice.range(2, 1, at: testPanicLocation) }
        == "slice index starts at 2 but ends at 1")
    #expect(panicMessage { () throws(Panic) in _ = try slice.from(4, at: testPanicLocation) }
        == "range start index 4 out of range for slice of length 3")
    #expect(panicMessage { () throws(Panic) in _ = try slice.splitAtMut(4, at: testPanicLocation) } == "mid > len")
}

@Test(.stdLocations) func rangesHeldAsValuesSliceAsRustsDo() throws {
    let values: ArraySlice<UInt8> = [1, 2, 3, 4, 5]
    let spent = RustRangeInclusive<Swift.UInt>(1, 2)
    _ = try spent.next()
    _ = try spent.next()
    #expect(try Slices.inclusive(values, spent, at: testPanicLocation).isEmpty)
    #expect(Array(try Slices.within(values, RustRange<Swift.UInt>(1, 3), at: testPanicLocation)) == [2, 3])
    #expect(panicMessage { () throws(Panic) in _ = try Slices.within(values, RustRange<Swift.UInt>(6, 2), at: testPanicLocation) }
        == "range start index 6 out of range for slice of length 5")
    #expect(panicMessage { () throws(Panic) in _ = try Slices.inclusive(values, RustRangeInclusive<Swift.UInt>(6, 5), at: testPanicLocation) }
        == "range start index 6 out of range for slice of length 5")
    #expect(panicMessage { () throws(Panic) in _ = try Slices.through(values, 4, 2, at: testPanicLocation) }
        == "slice index starts at 4 but ends at 3")
    #expect(panicMessage { () throws(Panic) in _ = try Slices.through(values, 1, 5, at: testPanicLocation) }
        == "range end index 5 out of range for slice of length 5")
}

@Test(.stdLocations) func aPairOfBoundsChecksItsEndFirst() throws {
    let values: ArraySlice<UInt8> = [1, 2, 3, 4, 5]
    #expect(Array(try Slices.bounded(values, .Excluded(1), .Included(3), at: testPanicLocation)) == [3, 4])
    #expect(panicMessage { () throws(Panic) in _ = try Slices.bounded(values, .Excluded(1), .Excluded(9), at: testPanicLocation) }
        == "range end index 9 out of range for slice of length 5")
    #expect(panicMessage { () throws(Panic) in _ = try Slices.bounded(values, .Excluded(3), .Excluded(3), at: testPanicLocation) }
        == "range end index 3 out of range for slice of length 5")
}

@Test(.stdLocations) func aPatternsRestIsWhatIsBetweenItsEnds() {
    let values: ArraySlice<Int32> = [9, 1, 2, 3, 9]
    let inner = values[1...]
    #expect(Array(Slices.rest(inner, 1, 1)) == [2, 3])
    let slice = MutSlice(vector: Vec<Int32>(elements: [1, 2, 3, 4]))
    #expect(slice.rest(1, 2).count == 1 && slice.rest(1, 2)[0] == 2)
    #expect(Array(Slices.rest(slice, 0, 1)) == [1, 2, 3])
}

@Test(.stdLocations) func aMutableSliceSortsAndSelectsTheElementsItViews() throws {
    let vector = Vec<Int32>(elements: [9, 4, 3, 1, 0])
    let slice = try MutSlice(vector: vector).range(1, 4, at: testPanicLocation)
    try Sorts.sort(slice, Integer<Int32>.PartialOrd.self, intLayout)
    #expect(vector.elements == [9, 1, 3, 4, 0])
    let (before, selected, after) = try Sorts.selectNthUnstable(
        MutSlice(vector: vector), 0, Integer<Int32>.PartialOrd.self, intLayout)
    #expect(selected.value == 0 && before.count == 0 && after.count == 4)
    #expect(panicMessage { () throws(Panic) in
        try Sorts.selectNthUnstable(
            slice, 5, Integer<Int32>.PartialOrd.self, intLayout)
    } == "partition_at_index index 5 greater than length of slice 3")
}
