import Testing

@testable import RydshiftMirror

/// Text of the island's own as it writes it to a program that reads addresses, at `at`, then the
/// capacity of a string where there is one.
private func islands(_ at: UInt64, _ text: Swift.String, capacity: UInt64? = nil) throws(Panic) -> [UInt8] {
    var writer = IslandWriter()
    writer.number(UInt8(3))
    writer.number(at)
    let bytes = Array(text.utf8)
    try writer.length(bytes.count)
    writer.raw(bytes[...])
    if let capacity { writer.number(capacity) }
    return writer.bytes
}

/// Where `text` lies as the reference generic code takes.
private func placed(_ text: Str) -> Swift.UInt? {
    RawPointers.placeAddress(RawPointers.placedText(text))?.address
}

@Test(.stdLocations) func textOfTheIslandsOwnLiesWhereTheIslandHasIt() throws {
    let text = try islandDecoded(IslandCodecs.text, try islands(0x1000, "one two"))
    #expect(text == str("one two"))
    #expect(text.placedAt == 0x1000 && placed(text) == 0x1000)
    // A piece lies as far into it as in the island's.
    let piece = Str(bytes: text.bytes[4...])
    #expect(piece.placedAt == 0x1004 && placed(piece) == 0x1004)
}

@Test(.stdLocations) func textOfTheIslandsOwnLiesThereForAsLongAsTheProgramHoldsIt() throws {
    var base: Swift.UInt?
    do {
        let text = try islandDecoded(IslandCodecs.text, try islands(0x5000, "kept"))
        base = IslandLentTextPlaces.base(text)
        #expect(base.flatMap { (start) in IslandLentTextPlaces.shared.lying(start) } == 0x5000)
    }
    let start = try #require(base)
    #expect(IslandLentTextPlaces.shared.lying(start) == nil)
}

@Test(.stdLocations) func emptyTextOfTheIslandsOwnLiesWhereTheIslandHasIt() throws {
    let text = try islandDecoded(IslandCodecs.text, try islands(0x2004, ""))
    #expect(text.isEmpty)
    #expect(text.placedAt == 0x2004)
}

@Test(.stdLocations) func aStringOfTheIslandsOwnHasItsBufferWhereTheIslandHasIt() throws {
    let string = try islandDecoded(IslandCodecs.string, try islands(0x3000, "ab", capacity: 8))
    #expect(string.bytes == Array("ab".utf8))
    #expect(string.str.placedAt == 0x3000)
}

@Test(.stdLocations) func textTheIslandHasNoAddressForLiesWhereItsBytesDo() throws {
    let text = try islandDecoded(IslandCodecs.text, [0, 2, 0, 0, 0, 0x61, 0x62])
    #expect(text.placedAt == text.lying)
}
