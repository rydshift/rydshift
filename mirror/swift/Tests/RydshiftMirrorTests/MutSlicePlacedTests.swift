import Testing

@testable import RydshiftMirror

// A mutable slice in a place both sides of a call reach: the other side reads each element made
// its own, and what it writes is made back into the original's slots.

private func widened(_ value: Int32) -> Int64 { Int64(value) }
private func narrowed(_ value: Int64) -> Int32 { Int32(truncatingIfNeeded: value) }

@Test(.stdLocations) func aPlacedSliceReadsEachElementMadeAndWritesEachBack() throws {
    let vector = Vec(elements: [Int32(1), 2, 3])
    let window = MutSlice(vector: vector)
    let view = window.crossed(widened, narrowed)
    #expect(Array(view.shared) == [1, 2, 3])
    try view.swap(0, 2, at: testPanicLocation)
    #expect(vector.elements == [3, 2, 1])
    view.reverse()
    #expect(vector.elements == [1, 2, 3])
    view.place(1).value = 20
    #expect(vector.elements == [1, 20, 3])
}

@Test(.stdLocations) func aViewedSlicesElementsLieWhereTheOriginalsDo() throws {
    let row = ElementRow(4, 4)
    let vector = Vec(elements: [Int32(1), 2, 3])
    let window = MutSlice(vector: vector).window(1..<3).laidOut(row)
    let view = window.crossed(widened, narrowed)
    #expect(view.place(1).placeAddress?.address == vector.elementPlace(2, row).address)
    // One nothing laid out lies there too, once it is.
    let unlaid = MutSlice(vector: vector).window(1..<3).crossed(widened, narrowed)
    #expect(unlaid.laidOut(row).place(0).placeAddress?.address == vector.elementPlace(1, row).address)
    #expect(unlaid.window(1..<2).laidOut(row).place(0).placeAddress?.address == vector.elementPlace(2, row).address)
}
