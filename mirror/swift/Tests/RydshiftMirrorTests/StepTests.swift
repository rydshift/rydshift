import Testing

@testable import RydshiftMirror

/// The values of `range`, in order, by their numbers.
func scalars(_ range: Iter<Unicode.Scalar>) throws -> [UInt32] {
    var values: [UInt32] = []
    while let scalar = try range.next() { values.append(scalar.value) }
    return values
}

@Test(.stdLocations) func aCharRangeStepsOverTheSurrogates() throws {
    let gap = RustRangeInclusive("\u{D7FE}" as Unicode.Scalar, "\u{E001}" as Unicode.Scalar)
    #expect(try scalars(gap) == [0xD7FE, 0xD7FF, 0xE000, 0xE001])
    #expect(try RustRangeInclusive("\u{D7FF}" as Unicode.Scalar, "\u{E000}" as Unicode.Scalar).count() == 2)
    #expect(Unicode.Scalar.stepsBetween("\u{D7FF}" as Unicode.Scalar, "\u{E000}" as Unicode.Scalar) == 1)
    let astral = RustRangeInclusive("\u{FFFF}" as Unicode.Scalar, "\u{10001}" as Unicode.Scalar)
    #expect(try scalars(astral) == [0xFFFF, 0x10000, 0x10001])
    #expect(try scalars(RustRange("a", "d")) == [0x61, 0x62, 0x63])
}

@Test(.stdLocations) func aCharStepStopsAtTheEndsOfChars() throws {
    let last: Unicode.Scalar = "\u{10FFFF}"
    #expect(Unicode.Scalar.forwardChecked(last, 1) == nil)
    #expect(Unicode.Scalar.forwardOverflowing(last, 1) == (last, true))
    #expect(Unicode.Scalar.backwardOverflowing("\0", 1) == ("\0", true))
    #expect(Unicode.Scalar.backwardChecked("\u{E000}" as Unicode.Scalar, 1) == "\u{D7FF}" as Unicode.Scalar)
    #expect(Unicode.Scalar.forwardChecked("\u{D7FF}" as Unicode.Scalar, 1) == "\u{E000}" as Unicode.Scalar)
    let through = RustRangeInclusive("\u{10FFFE}" as Unicode.Scalar, last)
    #expect(try scalars(through) == [0x10FFFE, 0x10FFFF])
    #expect(through.isEmpty)
}

@Test(.stdLocations) func aCharRangeIsSteppedFromBothEnds() throws {
    let range = RustRangeInclusive<Unicode.Scalar>("a", "e")
    #expect(try range.nextBack() == "e")
    #expect(try range.nth(1) == "b")
    #expect(try range.next() == "c")
    #expect(try range.nextBack() == "d")
    #expect(try range.next() == nil)
}
