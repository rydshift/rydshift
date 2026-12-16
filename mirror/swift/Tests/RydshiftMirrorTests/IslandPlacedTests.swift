import Testing

@testable import RydshiftMirror

/// Where, as the island writes it: the parameter, the place, the path, then the run.
private func at(_ parameter: UInt32, _ place: UInt32, _ path: [UInt32], _ range: (UInt64, UInt64)? = nil) -> IslandReader {
    var writer = IslandWriter()
    writer.number(UInt8(1))
    for word in [parameter, place, UInt32(path.count)] + path {
        writer.number(word)
    }
    if let (start, count) = range {
        writer.number(UInt8(1))
        writer.number(start)
        writer.number(count)
    } else {
        writer.number(UInt8(0))
    }
    return IslandReader(bytes: writer.bytes)
}

@Test(.stdLocations) func anElementGivenBackIsTheVectorsOwnAtItsPosition() throws {
    let vector = Vec<UInt32>(elements: [1, 2, 3])
    var writer = IslandWriter()
    writer.lent(object: vector, IslandCodecs.vec(IslandCodecs.u32)) { _, _ in }
    let lent = [writer.lent()]
    var reader = at(0, 0, [1])
    let second: MutRef<UInt32> = try IslandCodecs.placed(lent).decoding(&reader)
    second.value = 20
    #expect(vector.elements == [1, 20, 3])
}

@Test(.stdLocations) func thePayloadOfAnOptionIsFoundByTheParameterItWasLentIn() throws {
    var writer = IslandWriter()
    writer.lent(MutRef<UInt32>(holding: 7), IslandCodecs.u32)
    let first = writer.lent()
    let held = MutRef<UInt32?>(holding: 4)
    writer.lent(held, IslandCodecs.option(IslandCodecs.u32))
    var reader = at(1, 0, [0])
    let found: MutRef<UInt32> = try IslandCodecs.placed([first, writer.lent()]).decoding(&reader)
    found.value = 40
    #expect(held.value == 40)
}

@Test(.stdLocations) func aRunOfElementsIsASliceOfThemAndAnEmptyOneOfNone() throws {
    let vector = Vec<UInt32>(elements: [1, 2, 3, 4])
    var writer = IslandWriter()
    writer.lent(object: vector, IslandCodecs.vec(IslandCodecs.u32)) { _, _ in }
    let lent = [writer.lent()]
    var reader = at(0, 0, [], (1, 2))
    let middle: MutSlice<UInt32> = try IslandCodecs.placed(slice: lent).decoding(&reader)
    middle[0] = 0
    #expect(middle.count == 2)
    #expect(vector.elements == [1, 0, 3, 4])
    var none = IslandReader(bytes: [0])
    let empty: MutSlice<UInt32> = try IslandCodecs.placed(slice: lent).decoding(&none)
    #expect(empty.count == 0)
}
