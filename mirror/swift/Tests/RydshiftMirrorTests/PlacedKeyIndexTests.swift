import Testing

@testable import RydshiftMirror

/// `Index` of a vector by a key that is counted from its end.
private enum FromEnd: IndexWitness {
    static func index(_ value: Vec<UInt32>, _ index: UInt8, at _: Location) throws(Panic) -> UInt32 {
        value.elements[value.elements.count - Int(index)]
    }

    static func indexLent(_ value: MutRef<Vec<UInt32>>, _ index: UInt8, at _: Location) throws(Panic) -> MutRef<UInt32> {
        value.value.place(value.value.elements.count - Int(index))
    }
}

/// `Index` of a vector by as many elements as a slice holds.
private enum ByLength: IndexWitness {
    static func index(_ value: Vec<UInt32>, _ index: ArraySlice<UInt8>, at _: Location) throws(Panic) -> UInt32 {
        value.elements[index.count]
    }
}

private let here = Location(file: "index.rs", line: 1, column: 1)

@Test(.stdLocations) func anIndexHandedItsKeysPlaceReadsTheKey() throws {
    let vector = Vec(elements: [UInt32(4), 5, 6])
    let key = RawPointers.fixed(UInt8(1))
    #expect(try IndexByPlace<FromEnd>.index(vector, key, at: here) == 6)
    try IndexByPlace<FromEnd>.indexLent(RawPointers.fixed(vector), key, at: here).value = 9
    #expect(vector.elements == [4, 5, 9])
}

@Test(.stdLocations) func anIndexHandedASlicesWindowReadsItsElements() throws {
    let vector = Vec(elements: [UInt32(4), 5, 6])
    let window = MutSlice(vector: Vec(elements: [UInt8(7), 8, 9])).window(1..<3)
    #expect(try IndexByRow<ByLength, UInt8>.index(vector, window, at: here) == 6)
    #expect(try IndexByRow<ByLength, UInt8>.indexLent(RawPointers.fixed(vector), window, at: here).value == 6)
}

/// What counts each vector it drops.
private enum CountedVectors: DropGlue {
    nonisolated(unsafe) static var dropped = 0
    static func drop(_: Vec<UInt32>) throws(Panic) { dropped += 1 }
}

@Test func theGlueOfACowDropsOnlyWhatOneOwns() throws {
    let vector = Vec(elements: [UInt32(1)])
    try CowGlue<MutSlice<UInt32>, CountedVectors>.drop(.Borrowed(MutSlice(vector: vector)))
    #expect(CountedVectors.dropped == 0)
    try CowGlue<MutSlice<UInt32>, CountedVectors>.drop(.Owned(vector))
    #expect(CountedVectors.dropped == 1)
}
