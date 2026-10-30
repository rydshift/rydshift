import Testing

@testable import RydshiftMirror

func words(_ text: Str?) -> Swift.String? {
    text.map { Swift.String(decoding: $0.bytes, as: UTF8.self) }
}

@Test func textIsSlicedAtCharBoundariesAsRustSlicesIt() throws {
    let text = Str("héllo")
    #expect(panicMessage { () throws(Panic) in _ = try text.range(0, 2) } == "end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)")
    #expect(panicMessage { () throws(Panic) in _ = try Str("abc").through(3) } == "end byte index 3 is out of bounds for string of length 3")
    #expect(panicMessage { () throws(Panic) in _ = try Str("abc").through(1, 4) } == "end byte index 4 is out of bounds for string of length 3")
    #expect(words(text.getThrough(1, 2)) == "é")
    #expect(text.find(Str("ll")) == 3)
    #expect(text.find("z") == nil)
    #expect(words(try text.range(1, 3).from(0)) == "é")
}

@Test func aCharIsRemovedWhereItStarts() throws {
    let text = RustString(bytes: Array("héllo".utf8))
    #expect(try text.remove(1) == "é")
    #expect(Swift.String(decoding: text.bytes, as: UTF8.self) == "hllo")
    let short = RustString(bytes: Array("ab".utf8))
    #expect(panicMessage { () throws(Panic) in _ = try short.remove(2) } == "cannot remove a char from the end of a string")
}
