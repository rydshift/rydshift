import Testing

@testable import RydshiftMirror

/// What `escape` has left to give.
private func given(_ escape: AsciiEscape) throws -> [UInt8] {
    var bytes: [UInt8] = []
    while let byte = try escape.next() { bytes.append(byte) }
    return bytes
}

@Test func aBytesAsciiEscapeGivesWhatRustsWritesFromEitherEnd() throws {
    let newline = AsciiEscape.escapeDefault(0x0A)
    #expect(try newline.len() == 2)
    #expect(try newline.next() == 0x5C)
    #expect(try newline.nextBack() == 0x6E)
    #expect(try newline.next() == nil)
    #expect(try given(AsciiEscape.escapeDefault(0x7F)) == Array("\\x7f".utf8))
    #expect(try given(AsciiEscape.escapeDefault(0x22)) == [0x5C, 0x22])
    #expect(try given(AsciiEscape.escapeDefault(0x61)) == [0x61])
    let cloned = try AsciiEscape.Clone.clone(AsciiEscape.escapeDefault(0x09), at: testPanicLocation)
    #expect(try given(cloned) == Array("\\t".utf8))
}

@Test func aBytesAsciiEscapeWritesWhatItHasLeftUnpadded() throws {
    let tab = AsciiEscape.escapeDefault(0x09)
    let padded = try formatted { (formatter: Formatter) in
        formatter.width = 6
        return try AsciiEscape.Display.fmt(tab, formatter)
    }
    #expect(padded == "\\t")
    _ = try tab.next()
    let left = try formatted { value in try AsciiEscape.Display.fmt(tab, value) }
    #expect(left == "t")
    #expect(try debugged(tab, AsciiEscape.Debug.self) == "EscapeDefault { .. }")
}

@Test func aSliceIteratorsAsSliceIsWhatItHasLeft() throws {
    let iterator = Elements([Int32(1), 2, 3, 4], .sequential)
    _ = try iterator.next()
    _ = try iterator.nextBack()
    #expect(Array(iterator.asSlice()) == [2, 3])
}

@Test func aCharMadeUncheckedIsTheValue() {
    #expect(Char.fromU32Unchecked(0x41) == "A")
    #expect(Char.fromU32Unchecked(0x1_F600) == "\u{1F600}")
}
