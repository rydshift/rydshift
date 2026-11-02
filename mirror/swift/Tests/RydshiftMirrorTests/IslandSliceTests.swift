import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aSliceIsLentAsWhereItsElementsStart() {
    let values: [Int64] = [3, -4, 5]
    let read = Island.lendSlice(values[1...]) {
        (start: UnsafePointer<Int64>?, length: UInt) -> [Int64] in
        Array(UnsafeBufferPointer(start: start, count: Int(length)))
    }
    #expect(read == [-4, 5])
    let text = Island.lendText(Str("caf\u{E9}")) {
        (start: UnsafePointer<UInt8>?, length: UInt) -> [UInt8] in
        Array(UnsafeBufferPointer(start: start, count: Int(length)))
    }
    #expect(text == [0x63, 0x61, 0x66, 0xC3, 0xA9])
}

@Test(.stdLocations) func aCharSliceIsLentAsItsScalarValuesInFourBytes() {
    #expect(MemoryLayout<Unicode.Scalar>.size == 4)
    #expect(MemoryLayout<Unicode.Scalar>.stride == 4)
    #expect(MemoryLayout<Unicode.Scalar>.alignment == 4)
    let letters: [Unicode.Scalar] = ["a", "\u{E9}", "\u{1F600}"]
    let read = Island.lendChars(letters[...]) {
        (start: UnsafePointer<UInt32>?, length: UInt) -> [UInt32] in
        Array(UnsafeBufferPointer(start: start, count: Int(length)))
    }
    #expect(read == [0x61, 0xE9, 0x1F600])
}

@Test(.stdLocations) func anEmptySliceIsLentWithNoElements() {
    let empty: [Bool] = []
    let length = Island.lendSlice(empty[...]) {
        (start: UnsafePointer<Bool>?, length: UInt) -> UInt in length
    }
    #expect(length == 0)
}

@Test(.stdLocations) func aMutableSliceIsChangedWhereItsVectorHoldsIt() {
    let vector = Vec<UInt32>(elements: [1, 2, 3, 4])
    let window = MutSlice(vector: vector).window(1..<3)
    Island.lendMutSlice(window) { (start: UnsafeMutablePointer<UInt32>?, length: UInt) in
        guard let start else { return }
        for position in 0..<Int(length) {
            start[position] *= 10
        }
    }
    #expect(vector.elements == [1, 20, 30, 4])
}

@Test(.stdLocations) func aMutableCharSliceIsWrittenBackInTheArrayItBorrows() {
    var array: [Unicode.Scalar] = ["a", "b", "c"]
    let slice = MutSlice(
        array: MutRef(get: { array }, set: { (written: [Unicode.Scalar]) in array = written }))
    Island.lendMutChars(slice.window(0..<2)) {
        (start: UnsafeMutablePointer<UInt32>?, length: UInt) in
        guard let start else { return }
        for position in 0..<Int(length) {
            start[position] -= 0x20
        }
    }
    #expect(array == ["A", "B", "c"])
}
