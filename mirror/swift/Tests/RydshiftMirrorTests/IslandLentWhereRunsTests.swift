import Testing

@testable import RydshiftMirror

/// A run of `u32`s of the island's own as it writes it to a program that reads addresses, its first
/// element at `at`.
private func islands(_ at: UInt64, _ elements: [UInt32]) throws(Panic) -> [UInt8] {
    var writer = IslandWriter()
    writer.number(UInt32(elements.count) | placedRun)
    writer.number(UInt8(3))
    writer.number(at)
    writer.number(UInt64(4))
    writer.number(UInt64(4))
    for element in elements { writer.number(element) }
    return writer.bytes
}

/// Where the first element of `elements` lies, as the window the program holds of a run it is lent.
private func lying(_ elements: ArraySlice<UInt32>) -> Swift.UInt? {
    RawPointers.placeAddress(MutSlice(slice: RawPointers.fixed(elements)).lent)?.address
}

@Test(.stdLocations) func aRunOfTheIslandsOwnLiesWhereTheIslandHasIt() throws {
    let run = try islandDecoded(IslandCodecs.slice(IslandCodecs.u32), try islands(0x1000, [5, 6, 7]))
    #expect(Array(run) == [5, 6, 7])
    #expect(lying(run) == 0x1000)
    let window = MutSlice(slice: RawPointers.fixed(run))
    #expect(window.place(2).placeAddress?.address == 0x1008)
    #expect(RawPointers.elementsPointer(window).placeAddress?.address == 0x1000)
    // A part of it lies as far into it as in the island's.
    #expect(lying(run[1...]) == 0x1004)
}

@Test(.stdLocations) func anEmptyRunOfTheIslandsOwnLiesWhereItStarts() throws {
    let run = try islandDecoded(IslandCodecs.slice(IslandCodecs.u32), try islands(0x2008, []))
    #expect(run.isEmpty)
    #expect(IslandLentRunPlaces.lying(run)?.place.address == 0x2008)
}

@Test(.stdLocations) func aRunThatSaysNothingOfWhereItIsHasNoPlaceOfTheIslands() throws {
    let run = try islandDecoded(IslandCodecs.slice(IslandCodecs.u32), [2, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0])
    #expect(Array(run) == [1, 2])
    #expect(IslandLentRunPlaces.lying(run) == nil)
    #expect(lying(run) == nil)
}
