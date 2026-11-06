import Testing

@testable import RydshiftMirror

/// The text of `characters`.
func joined(_ characters: Elements<Unicode.Scalar>) throws -> Swift.String {
    var text = ""
    while let character = try characters.next() { text.unicodeScalars.append(character) }
    return text
}

/// `text` as the runtime holds it.
func str(_ text: Swift.String) -> Str {
    Str(bytes: ArraySlice(Array(text.utf8)))
}

/// The text of a `String` of the runtime's.
func plain(_ text: RustString) -> Swift.String {
    Swift.String(decoding: text.bytes, as: UTF8.self)
}

@Test(.stdLocations) func aCharMapsToTheCharsUnicodeMapsItTo() throws {
    #expect(try joined(Char.toUppercase("ß")) == "SS")
    #expect(try joined(Char.toLowercase("İ")) == "i\u{307}")
    #expect(Char.toLowercase("İ").left == 2)
    #expect(try joined(Char.toLowercase("ǅ")) == "ǆ")
    #expect(try joined(Char.toUppercase("ﬁ")) == "FI")
    #expect(try joined(Char.toUppercase("1")) == "1")
}

@Test(.stdLocations) func textMapsItsCaseWithTheFinalSigma() throws {
    #expect(plain(try str("ΣΑΣ ΟΔΟΣ").toLowercase()) == "σας οδος")
    #expect(plain(try str("straße").toUppercase()) == "STRASSE")
    #expect(plain(try str("Σ").toLowercase()) == "σ")
    #expect(plain(str("Hello, Wörld").toAsciiUppercase()) == "HELLO, WöRLD")
    #expect(plain(str("ÀB").toAsciiLowercase()) == "Àb")
}

@Test(.stdLocations) func charsAreClassifiedAsRustClassifiesThem() {
    #expect(Char.isLowercase("ﬀ"))
    #expect(Char.isUppercase("Ⅻ"))
    #expect(!Char.isAlphabetic("1"))
    #expect(Char.isNumeric("½"))
    #expect(Char.isAlphanumeric("é"))
    #expect(Char.isAsciiPunctuation("~"))
    #expect(!Char.isAsciiPunctuation(" "))
    #expect(Char.eqIgnoreAsciiCase("Q", "q"))
    #expect(!Char.eqIgnoreAsciiCase("É", "é"))
    #expect([Char.lenUtf8("a"), Char.lenUtf8("é"), Char.lenUtf8("€"), Char.lenUtf8("😀")] == [1, 2, 3, 4])
}

@Test(.stdLocations) func digitsAreReadAndWrittenInARadix() throws {
    #expect(try Char.toDigit("z", 36) == 35)
    #expect(try Char.toDigit("Z", 36) == 35)
    #expect(try Char.toDigit("a", 10) == nil)
    #expect(try Char.toDigit("7", 8) == 7)
    #expect(try Char.fromDigit(11, 16) == "b")
    #expect(try Char.fromDigit(16, 16) == nil)
    #expect(
        panicked { () throws(Panic) in try Char.toDigit("1", 37) }
            == "to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive")
    #expect(panicked { () throws(Panic) in try Char.toDigit("1", 1) } != nil)
    #expect(panicked { () throws(Panic) in try Char.fromDigit(1, 37) } == "from_digit: radix is too high (maximum 36)")
}
