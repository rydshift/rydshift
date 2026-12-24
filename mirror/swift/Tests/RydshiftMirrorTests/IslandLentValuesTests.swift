import Testing

@testable import RydshiftMirror

/// A value the program holds in a place of its own, which a reference to it has the address of.
private final class Held {
    var value: UInt16
    init(_ value: UInt16) { self.value = value }
}

/// The reference to `held`, where it lies.
private func reference(to held: Held) -> MutRef<UInt16> {
    MutRef(get: { held.value }, set: { (written: UInt16) in held.value = written })
        .placed(at: PlaceAddress(held))
}

/// The bytes of `numbers`, each a `u32` as the island writes it.
private func words(_ numbers: [UInt32]) -> [UInt8] {
    numbers.flatMap { (number: UInt32) -> [UInt8] in
        (0..<4).map { (index: Swift.Int) in UInt8(truncatingIfNeeded: number >> (index * 8)) }
    }
}

/// A call that lends a byte, then `first` and `second` behind references, at 1 and at 3.
private func lending(_ first: MutRef<UInt16>, _ second: MutRef<UInt16>) throws(Panic) -> IslandWriter {
    var writer = Island.givingLentValues(Island.begin())
    try IslandCodecs.u8.encode(9, &writer)
    try IslandCodecs.heldValue(IslandCodecs.u16).encode(first, &writer)
    try IslandCodecs.heldValue(IslandCodecs.u16).encode(second, &writer)
    return writer
}

@Test(.stdLocations) func aReferenceLentIsNotedByWhereItsValueIsWritten() throws {
    let first = Held(7)
    let second = Held(8)
    let writer = try lending(reference(to: first), reference(to: second))
    #expect(writer.bytes == [9, 7, 0, 8, 0])
    #expect(writer.lentValues?.keys.sorted() == [1, 3])
    #expect(writer.lentValues?[1]?.count == 1 && writer.lentValues?[3]?.count == 1)
    // A call whose answer gives none back notes none.
    var plain = Island.begin()
    try IslandCodecs.heldValue(IslandCodecs.u16).encode(reference(to: first), &plain)
    #expect(plain.lentValues == nil)
}

@Test(.stdLocations) func aReferenceGivenBackToWhatWasLentIsTheProgramsOwn() throws {
    let first = Held(7)
    let second = Held(8)
    let writer = try lending(reference(to: first), reference(to: second))
    var reader = IslandReader(bytes: [8, 0, 5, 0, 7, 0] + words([0, 3, 4, 1, 2]))
    reader.givenLentValues(writer.lentValues ?? [:])
    #expect(reader.bytes.count == 6)
    let wire = IslandCodecs.heldValue(IslandCodecs.u16)
    let given = try wire.decode(&reader)
    #expect(given.placeAddress?.storage === second)
    // One of the island's own is of no place.
    let island = try wire.decode(&reader)
    #expect(island.placeAddress == nil && island.value == 5)
    let again = try wire.decode(&reader)
    #expect(again.placeAddress?.storage === first)
    try reader.finish()
    // What is read through it is the program's value, where it is.
    again.value = 11
    #expect(first.value == 11)
}

/// A number and a flag, whose value starts with the number's.
private struct Flagged {
    var number: UInt16
    var flag: UInt8
}

/// `Flagged`, as its fields in order.
private func flaggedCodec() -> IslandCodec<Flagged> {
    IslandCodec<Flagged>(
        encode: { (value: Flagged, writer: inout IslandWriter) throws(Panic) in
            try IslandCodecs.u16.encode(value.number, &writer)
            try IslandCodecs.u8.encode(value.flag, &writer)
        },
        decode: { (reader: inout IslandReader) throws(Panic) -> Flagged in
            let number = try IslandCodecs.u16.decode(&reader)
            return Flagged(number: number, flag: try IslandCodecs.u8.decode(&reader))
        })
}

@Test(.stdLocations) func theReferenceGivenBackIsTheOneOfItsTypeWhereOthersStartToo() throws {
    // The flagged number and its number are lent where both start.
    let number = Held(4)
    let flagged = MutRef(holding: Flagged(number: 4, flag: 1))
    var reader = IslandReader(bytes: [4, 0, 1, 4, 0] + words([0, 0, 3, 0, 2]))
    reader.givenLentValues([0: [flagged, reference(to: number)]])
    let givenFlagged = try IslandCodecs.heldValue(flaggedCodec()).decode(&reader)
    givenFlagged.value = Flagged(number: 9, flag: 2)
    #expect(flagged.value.number == 9)
    let givenNumber = try IslandCodecs.heldValue(IslandCodecs.u16).decode(&reader)
    #expect(givenNumber.placeAddress?.storage === number)
    try reader.finish()
}

@Test(.stdLocations) func anAnswerThatGivesNoneBackSaysSo() throws {
    var reader = IslandReader(bytes: [7, 0] + words([0]))
    reader.givenLentValues([:])
    let given = try IslandCodecs.heldValue(IslandCodecs.u16).decode(&reader)
    #expect(given.placeAddress == nil && given.value == 7)
    try reader.finish()
}

@Test(.stdLocations) func aReferenceToWhatTheProgramNotedNoPlaceOfIsOfNoPlace() throws {
    let held = Held(7)
    var reader = IslandReader(bytes: [7, 0] + words([0, 3, 1]))
    reader.givenLentValues([1: [reference(to: held)]])
    #expect(reader.bytes.count == 2)
    let given = try IslandCodecs.heldValue(IslandCodecs.u16).decode(&reader)
    #expect(given.placeAddress == nil && given.value == 7)
}

@Test(.stdLocations) func anAnswerTooShortForItsCountEndsTheProcess() async {
    await #expect(processExitsWith: .failure) {
        var reader = IslandReader(bytes: [7, 0] + words([0, 1, 2]))
        reader.givenLentValues([:])
    }
}
