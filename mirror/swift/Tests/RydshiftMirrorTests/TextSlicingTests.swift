import Testing

@testable import RydshiftMirror

func words(_ text: Str?) -> Swift.String? {
    text.map { value in Swift.String(decoding: value.bytes, as: UTF8.self) }
}

@Test(.stdLocations) func textIsSlicedAtCharBoundariesAsRustSlicesIt() throws {
    let text = Str("héllo")
    #expect(panicMessage { () throws(Panic) in _ = try text.range(0, 2, at: testPanicLocation) } == "end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)")
    #expect(panicMessage { () throws(Panic) in _ = try Str("abc").through(3, at: testPanicLocation) } == "end byte index 3 is out of bounds for string of length 3")
    #expect(panicMessage { () throws(Panic) in _ = try Str("abc").through(1, 4, at: testPanicLocation) } == "end byte index 4 is out of bounds for string of length 3")
    #expect(words(text.getThrough(1, 2)) == "é")
    #expect(text.find(Str("ll")) == 3)
    #expect(text.find("z") == nil)
    #expect(words(try text.range(1, 3, at: testPanicLocation).from(0, at: testPanicLocation)) == "é")
}

@Test(.stdLocations) func aCharIsRemovedWhereItStarts() throws {
    let text = RustString(bytes: Array("héllo".utf8))
    #expect(try text.remove(1, at: testPanicLocation) == "é")
    #expect(Swift.String(decoding: text.bytes, as: UTF8.self) == "hllo")
    let short = RustString(bytes: Array("ab".utf8))
    #expect(panicMessage { () throws(Panic) in _ = try short.remove(2, at: testPanicLocation) } == "cannot remove a char from the end of a string")
}

@Test(.stdLocations) func charsGiveTheTextTheyHaveLeft() throws {
    let characters = Chars(Str("aé😀z"))
    #expect(words(characters.asStr()) == "aé😀z")
    _ = try characters.next()
    _ = try characters.nextBack()
    #expect(words(characters.asStr()) == "é😀")
    _ = try characters.next()
    _ = try characters.next()
    #expect(words(characters.asStr()) == "")
}

@Test func getMutLendsTheTextItSelectsWhoseWritesReachTheText() throws {
    var text = Str("café au lait")
    let lent = MutRef(get: { text }, set: { written in text = written })
    let part = Str.ByRange<RustRange<Swift.UInt>>.getMut(RustRange(0, 3), lent)
    #expect(words(part?.value) == "caf")
    if let part { part.value = Str("CAF") }
    #expect(words(text) == "CAFé au lait")
    #expect(Str.ByRange<RustRange<Swift.UInt>>.getMut(RustRange(0, 4), lent) == nil)
    #expect(Str.ByRange<RustRange<Swift.UInt>>.getMut(RustRange(0, 20), lent) == nil)
}
