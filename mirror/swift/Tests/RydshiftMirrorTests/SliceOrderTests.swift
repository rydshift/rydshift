import Testing

@testable import RydshiftMirror

typealias FloatVec = Vec<Double>.PartialOrd<Floating<Double>.PartialOrd>
typealias FloatSlice = Slices<Double>.PartialOrd<Floating<Double>.PartialOrd>

@Test(.stdLocations) func vectorsCompareByTheirSlicesPartialCmp() throws {
    let unordered = Vec(elements: [1.0, Double.nan])
    let ordered = Vec(elements: [1.0, 2.0])
    #expect(try FloatVec.partialCmp(unordered, ordered, at: testPanicLocation) == nil)
    #expect(try FloatVec.partialCmp(Vec(elements: [1.0]), Vec(elements: [1.0, 0.0]), at: testPanicLocation) == .Less)
    #expect(try Vec<Int32>.Ord<Integer<Int32>.Ord>.cmp(Vec(elements: [2]), Vec(elements: [1, 9])) == .Greater)
    // A vector's `le` is Rust's default of its `partial_cmp`.
    #expect(try !FloatVec.le(unordered, ordered, at: testPanicLocation))
    #expect(try FloatVec.le(Vec(elements: [1.0]), Vec(elements: [1.0, 0.0]), at: testPanicLocation))
}

@Test(.stdLocations) func slicesChainTheirElementsComparisons() throws {
    let left: ArraySlice<Double> = [1.0, .nan]
    let right: ArraySlice<Double> = [1.0, 2.0]
    #expect(try !FloatSlice.lt(left, right, at: testPanicLocation))
    #expect(try !FloatSlice.le(left, right, at: testPanicLocation))
    #expect(try !FloatSlice.gt(left, right, at: testPanicLocation))
    #expect(try !FloatSlice.ge(left, right, at: testPanicLocation))
}

@Test(.stdLocations) func anOpenRangeStepsAsTheProgramChecksOverflow() throws {
    let wrapping = RustRangeFrom(UInt8(254), .wrapping)
    #expect(try wrapping.next() == 254)
    #expect(try wrapping.nth(0) == 255)
    #expect(try wrapping.next() == 0)
    #expect(try wrapping.sizeHint() == (Swift.UInt.max, nil))
    let checked = RustRangeFrom(UInt8(255), .checked)
    #expect(panicMessage { () throws(Panic) in _ = try checked.next() } == "attempt to add with overflow")
    let scalars = RustRangeFrom(Unicode.Scalar("\u{10FFFF}"), .wrapping)
    #expect(panicMessage { () throws(Panic) in _ = try scalars.next() } == "overflow in `Step::forward`")
}
