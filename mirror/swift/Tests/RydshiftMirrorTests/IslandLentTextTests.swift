import Testing

@testable import RydshiftMirror

/// The number of 8 bytes at `start` in `bytes`, least significant first.
private func number(_ bytes: [UInt8], _ start: Swift.Int) -> UInt64 {
    bytes[start..<(start + 8)].reversed().reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
}

/// `value` as a call lends it.
private func lent(_ value: Str) throws(Panic) -> [UInt8] {
    var writer = IslandWriter()
    try IslandCodecs.text.encode(value, &writer)
    return writer.bytes
}

/// Where in its storage `text` starts.
private func address(_ text: Str) -> Swift.UInt {
    text.bytes.withUnsafeBufferPointer { (buffer) -> Swift.UInt in
        buffer.baseAddress.map { Swift.UInt(bitPattern: $0) } ?? 0
    }
}

@Test(.stdLocations) func textIsLentWithTheStorageItIsIn() throws {
    let whole = Str(bytes: Array("abcd".utf8)[...])
    let piece = Str(bytes: whole.bytes[2..<4])
    let wholeBytes = try lent(whole)
    let pieceBytes = try lent(piece)
    #expect(wholeBytes[0] == 1 && pieceBytes[0] == 1)
    let allocation = number(wholeBytes, 1)
    #expect(allocation != 0 && number(wholeBytes, 9) == 0)
    // A piece of the text is in its storage, as far from its start as in the program.
    #expect(number(pieceBytes, 1) == allocation && number(pieceBytes, 9) == 2)
    #expect(Array(pieceBytes[17...]) == [2, 0, 0, 0, 0x63, 0x64])
}

@Test(.stdLocations) func textOfOtherStorageIsLentFromIt() throws {
    let one = Str(bytes: Array("same".utf8)[...])
    let other = Str(bytes: Array("same".utf8)[...])
    let first = number(try lent(one), 1)
    let second = number(try lent(other), 1)
    #expect(first != second)
}

@Test(.stdLocations) func textTheIslandGivesBackFromItsCopyIsTheProgramsOwn() throws {
    let whole = Str(bytes: Array("wxyz".utf8)[...])
    var writer = IslandWriter()
    try writer.lentText(whole)
    let state = ThreadState.current
    state.lentTexts.append(writer.lentTexts)
    defer { state.lentTexts.removeLast() }
    let allocation = number(writer.bytes, 1)
    var answer = IslandWriter()
    answer.number(UInt8(1))
    answer.number(allocation)
    answer.number(UInt64(1))
    try answer.length(2)
    answer.raw(Array("xy".utf8)[...])
    let given = try islandDecoded(IslandCodecs.text, answer.bytes)
    #expect(given == str("xy"))
    #expect(address(given) == address(whole) + 1)
    // Text in no copy, or in one of what the call did not lend, is text of its own.
    #expect(try islandDecoded(IslandCodecs.text, [0, 2, 0, 0, 0, 0x61, 0x62]) == str("ab"))
}
