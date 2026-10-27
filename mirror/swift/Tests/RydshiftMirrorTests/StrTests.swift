import Testing

@testable import RydshiftMirror

/// The text of a `str` of the runtime's, where there is one.
func plain(_ text: Str?) -> Swift.String? {
    text.map { (text: Str) in Swift.String(decoding: text.bytes, as: UTF8.self) }
}

@Test func textIsStrippedOfAPatternAtEitherEnd() {
    #expect(plain(str("rust").stripPrefix("r")) == "ust")
    #expect(plain(str("rust").stripPrefix(str("ru"))) == "st")
    #expect(plain(str("rust").stripPrefix("x")) == nil)
    #expect(plain(str("été").stripSuffix("é")) == "ét")
    #expect(plain(str("été").stripSuffix(str(""))) == "été")
}

@Test func textIsInsertedWhereACharStarts() throws {
    #expect(str("é").isCharBoundary(0))
    #expect(!str("é").isCharBoundary(1))
    #expect(str("é").isCharBoundary(2))
    #expect(!str("é").isCharBoundary(3))
    let text = RustString(str("ac"))
    try text.insert(1, "b")
    try text.insertStr(0, str(">> "))
    #expect(plain(text) == ">> abc")
    let accented = RustString(str("é"))
    #expect(
        panicked { () throws(Panic) in try accented.insert(1, "x") }
            == "assertion failed: self.is_char_boundary(idx)")
}

@Test func textIsCutWhereACharStarts() throws {
    let text = RustString(str("aé"))
    #expect(text.pop() == "é")
    #expect(plain(text) == "a")
    try text.truncate(5)
    #expect(plain(text) == "a")
    let accented = RustString(str("é"))
    #expect(
        panicked { () throws(Panic) in try accented.truncate(1) }
            == "assertion failed: self.is_char_boundary(new_len)")
    try accented.truncate(0)
    #expect(accented.pop() == nil)
}
