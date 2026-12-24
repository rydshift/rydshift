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

/// What the island writes of a reference whose value is `at` bytes into the answer: to what was
/// written at `written`, down the parts `path`.
private func toLent(_ at: UInt32, _ written: UInt32, _ path: [UInt32] = []) -> [UInt8] {
    words([at]) + [0] + words([written, UInt32(path.count)] + path)
}

/// What it writes of one to its own memory, at `address`.
private func toOwn(_ at: UInt32, _ address: UInt32) -> [UInt8] {
    words([at]) + [1] + words([address, 0])
}

/// The bytes of `answer`, then where its references refer.
private func answered(_ answer: [UInt8], _ given: [[UInt8]]) -> [UInt8] {
    let said = given.flatMap { $0 }
    return answer + said + words([UInt32(said.count)])
}

/// A call that lends a byte, then `first` and `second` behind references, at 1 and at 3.
private func lending(_ first: MutRef<UInt16>, _ second: MutRef<UInt16>) throws(Panic) -> IslandWriter {
    var writer = Island.givingLentValues(Island.begin())
    try IslandCodecs.u8.encode(9, &writer)
    try IslandCodecs.heldValue(IslandCodecs.u16, "u16").encode(first, &writer)
    try IslandCodecs.heldValue(IslandCodecs.u16, "u16").encode(second, &writer)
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
    try IslandCodecs.heldValue(IslandCodecs.u16, "u16").encode(reference(to: first), &plain)
    #expect(plain.lentValues == nil)
}

@Test(.stdLocations) func aReferenceGivenBackToWhatWasLentIsTheProgramsOwn() throws {
    let first = Held(7)
    let second = Held(8)
    let writer = try lending(reference(to: first), reference(to: second))
    var reader = IslandReader(bytes: answered([8, 0, 5, 0, 7, 0], [toLent(0, 3), toOwn(2, 4096), toLent(4, 1)]))
    try reader.givenLentValues(writer.lentValues ?? [:])
    #expect(reader.bytes.count == 6)
    let wire = IslandCodecs.heldValue(IslandCodecs.u16, "u16")
    let given = try wire.decode(&reader)
    #expect(given.placeAddress?.storage === second)
    // One of the island's own lies where the island has it.
    let island = try wire.decode(&reader)
    #expect(island.placeAddress?.address == 4096 && island.value == 5)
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

@Test(.stdLocations) func eachReferenceTakesItsOwnWhereOthersStartToo() throws {
    // The flagged number and its number are given back where both start, the outer first.
    let number = Held(4)
    let flagged = MutRef(holding: Flagged(number: 4, flag: 1))
    var reader = IslandReader(bytes: answered([4, 0, 1, 4, 0], [toLent(0, 0), toOwn(3, 64), toLent(3, 0)]))
    let noted = { (reference: Any, kind: Swift.String) in
        IslandLentValue(
            reference: reference, kind: kind, place: IslandPlace(read: { reference }, write: { _ in }, parts: nil),
            lying: { nil })
    }
    try reader.givenLentValues([0: [noted(flagged, "Flagged"), noted(reference(to: number), "u16")]])
    let givenFlagged = try IslandCodecs.heldValue(flaggedCodec(), "Flagged").decode(&reader)
    givenFlagged.value = Flagged(number: 9, flag: 2)
    #expect(flagged.value.number == 9)
    // One the program keeps no place of takes what the island says of it all the same.
    let givenNumber = try IslandCodecs.passed(IslandCodecs.heldValue(IslandCodecs.u16, "u16")).decode(&reader)
    #expect(givenNumber.placeAddress?.storage === number)
    try reader.finish()
}

/// A number the program holds as an object.
private final class Numbered {
    let number: UInt16
    init(_ number: UInt16) { self.number = number }
}

@Test(.stdLocations) func anObjectGivenBackIsTheProgramsOwn() throws {
    let codec = IslandCodecs.referred(
        IslandCodec<Numbered>(
            encode: { (value: Numbered, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.u16.encode(value.number, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Numbered in
                Numbered(try IslandCodecs.u16.decode(&reader))
            }), "Numbered")
    let numbered = Numbered(6)
    var writer = Island.givingLentValues(Island.begin())
    try codec.encode(numbered, &writer)
    var reader = IslandReader(bytes: answered([6, 0, 6, 0], [toLent(0, 0), toOwn(2, 64)]))
    try reader.givenLentValues(writer.lentValues ?? [:])
    #expect(try codec.decode(&reader) === numbered)
    let own = try codec.decode(&reader)
    #expect(own !== numbered && RawPointers.objectAddress(own) == 64)
    #expect(RawPointers.objectAddress(numbered) != 64)
    try reader.finish()
}

@Test(.stdLocations) func aPartOfWhatWasLentLiesWhereTheProgramHasIt() throws {
    // Two numbers in an array of the program's, eight bytes apart there.
    let holder = Held(0)
    let numbers = MutRef<[UInt16]>(holding: [5, 6]).placed(at: PlaceAddress(holder))
    let array = IslandCodecs.heldValue(IslandCodecs.array(IslandCodecs.u16, length: 2), "[u16; 2]")
    var writer = Island.givingLentValues(
        Island.begin(),
        IslandLentLayouts(["[u16; 2]"], [.elements(1, ElementRow(8, 8), apart: false)]))
    try array.encode(numbers, &writer)
    var reader = IslandReader(bytes: answered([6, 0], [toLent(0, 0, [1])]))
    try reader.givenLentValues(writer.lentValues ?? [:], writer.lentLayouts)
    let second = try IslandCodecs.heldValue(IslandCodecs.u16, "u16").decode(&reader)
    #expect(second.placeAddress?.address == PlaceAddress(holder).address + 8)
    second.value = 9
    #expect(numbers.value == [5, 9])
}

@Test(.stdLocations) func anElementOfARunThatWasLentLiesWhereItsBufferDoes() throws {
    let vector = Vec<UInt16>(elements: [7, 8, 9], growth: VecGrowth(size: 2, align: 2), cap: 3)
    let slice = IslandCodecs.heldSlice(IslandCodecs.u16, "[u16]")
    var writer = Island.givingLentValues(
        Island.begin(), IslandLentLayouts(["[u16]"], [.elements(1, ElementRow(2, 2), apart: true)]))
    try slice.encode(MutSlice(vector: vector), &writer)
    var reader = IslandReader(bytes: answered([9, 0], [toLent(0, 0, [2])]))
    try reader.givenLentValues(writer.lentValues ?? [:], writer.lentLayouts)
    let last = try IslandCodecs.heldValue(IslandCodecs.u16, "u16").decode(&reader)
    #expect(last.placeAddress?.address == vector.elementPlace(2, ElementRow(2, 2)).address)
}

@Test(.stdLocations) func anAnswerThatGivesNoneBackSaysSo() throws {
    var reader = IslandReader(bytes: answered([7, 0], []))
    try reader.givenLentValues([:])
    let given = try IslandCodecs.heldValue(IslandCodecs.u16, "u16").decode(&reader)
    #expect(given.placeAddress == nil && given.value == 7)
    try reader.finish()
}

@Test(.stdLocations) func aReferenceIntoAnAllocationBothSidesShareLiesInIt() throws {
    let holder = Held(7)
    let shared = IslandLentValue(
        reference: reference(to: holder), kind: "u16",
        place: IslandParts.referred(reference(to: holder), IslandCodecs.u16), lying: { PlaceAddress(holder) })
    let said = answered([7, 0, 7, 0], [words([0]) + [2] + words([77, 0, 0]), words([2]) + [2] + words([5, 0, 0])])
    var reader = IslandReader(bytes: said)
    try reader.givenLentValues([:], IslandLentLayouts([], [])) { $0 == 77 ? shared : nil }
    let wire = IslandCodecs.heldValue(IslandCodecs.u16, "u16")
    #expect(try wire.decode(&reader).placeAddress?.storage === holder)
    // One the program lets go of has no place it can name.
    let gone = try wire.decode(&reader)
    #expect(gone.placeAddress == nil && gone.value == 7)
    try reader.finish()
}

@Test(.stdLocations) func anAnswerTooShortForWhatItSaysEndsTheProcess() async {
    await #expect(processExitsWith: .failure) {
        var reader = IslandReader(bytes: [7, 0] + words([9]))
        try reader.givenLentValues([:])
    }
}
