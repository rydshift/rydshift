import Testing

@testable import RydshiftMirror

/// A vector of `u32`s of the island's own at `at`, as the island gives it to a program that reads
/// addresses: its run, then its capacity and layout.
private func islandVector(_ at: UInt64, _ elements: [UInt32], cap: UInt64) -> [UInt8] {
    var writer = IslandWriter()
    writer.number(UInt32(elements.count) | placedRun)
    writer.number(UInt8(3))
    writer.number(at)
    writer.number(UInt64(4))
    writer.number(UInt64(4))
    for element in elements { writer.number(element) }
    writer.number(cap)
    writer.number(UInt64(4))
    writer.number(UInt64(4))
    return writer.bytes
}

private let row = ElementRow(4, 4)

@Test(.stdLocations) func aVectorOfTheIslandsOwnHasItsBufferWhereTheIslandHasIt() throws {
    let vector = try islandDecoded(IslandCodecs.vec(IslandCodecs.u32), islandVector(0x4000, [1, 2], cap: 3))
    #expect(vector.elements == [1, 2])
    #expect(vector.capacity == 3)
    #expect(vector.elementPlace(0, row).address == 0x4000)
    #expect(vector.elementPlace(1, row).address == 0x4004)
    // Room for one more keeps it there, as Rust's buffer stays.
    try vector.push(3)
    #expect(vector.elementPlace(2, row).address == 0x4008)
    // Past its capacity its elements move, as Rust's do when the buffer grows.
    try vector.push(4)
    #expect(vector.elementPlace(0, row).address != 0x4000)
}

@Test(.stdLocations) func aVectorWithNoRoomLiesAtTheAlignmentOfAnElement() throws {
    let vector = try islandDecoded(IslandCodecs.vec(IslandCodecs.u32), islandVector(4, [], cap: 0))
    #expect(vector.elementPlace(0, row).address == 4)
}

@Test(.stdLocations) func aVectorThatSaysNothingOfWhereItIsLiesInStorageOfItsOwn() throws {
    var writer = IslandWriter()
    writer.number(UInt32(1))
    writer.number(UInt32(9))
    writer.number(UInt64(1))
    writer.number(UInt64(4))
    writer.number(UInt64(4))
    let vector = try islandDecoded(IslandCodecs.vec(IslandCodecs.u32), writer.bytes)
    #expect(vector.elements == [9])
    #expect(vector.elementPlace(0, row).dangling == nil)
}

@Test(.stdLocations) func aBoxedSliceOfTheIslandsOwnLiesWhereTheIslandHasIt() throws {
    var writer = IslandWriter()
    writer.number(UInt32(2) | placedRun)
    writer.number(UInt8(3))
    writer.number(UInt64(0x5000))
    writer.number(UInt64(4))
    writer.number(UInt64(4))
    writer.number(UInt32(5))
    writer.number(UInt32(6))
    let boxed = try islandDecoded(IslandCodecs.box(IslandCodecs.slice(IslandCodecs.u32)), writer.bytes)
    #expect(Array(boxed.value) == [5, 6])
    #expect(boxed.lying.address == 0x5000)
    #expect(MutSlice(boxed: boxed).laidOut(row).place(1).placeAddress?.address == 0x5004)
}

@Test(.stdLocations) func aBoxedStrOfTheIslandsOwnLiesWhereTheIslandHasIt() throws {
    var writer = IslandWriter()
    writer.number(UInt8(3))
    writer.number(UInt64(0x6000))
    try writer.length(3)
    writer.raw(Array("xyz".utf8)[...])
    let boxed = try islandDecoded(IslandCodecs.box(IslandCodecs.text), writer.bytes)
    #expect(Array(boxed.value.bytes) == Array("xyz".utf8))
    #expect(boxed.lying.address == 0x6000 && boxed.value.placedAt == 0x6000)
}

@Test(.stdLocations) func aStringOfTheIslandsOwnHasRoomForItsCapacityWhereTheIslandHasIt() throws {
    var writer = IslandWriter()
    writer.number(UInt8(3))
    writer.number(UInt64(0x7000))
    try writer.length(2)
    writer.raw(Array("ab".utf8)[...])
    writer.number(UInt64(8))
    let string = try islandDecoded(IslandCodecs.string, writer.bytes)
    #expect(string.str.placedAt == 0x7000)
    #expect(string.bytes.capacity >= 8)
}
