import Testing

@testable import RydshiftMirror

/// Each piece an iterator of text gives, as Swift text.
func pieces(_ iterator: Iter<Str>) throws -> [Swift.String] {
    try taken(iterator).map { (piece: Str) in Swift.String(decoding: piece.bytes, as: UTF8.self) }
}

func digit(_ character: Unicode.Scalar) throws(Panic) -> Swift.Bool {
    Char.isAsciiDigit(character)
}

@Test(.stdLocations) func textIsSplitAsRustSplitsIt() throws {
    #expect(try pieces(str("a,b,,c").split(.char(","))) == ["a", "b", "", "c"])
    #expect(try pieces(str("a1b2c").split(.predicate(digit))) == ["a", "b", "c"])
    #expect(try pieces(str("a-b c\td").split(.chars(["-", " ", "\t"], .array))) == ["a", "b", "c", "d"])
    #expect(try pieces(str("🦀a🦀b🦀").split(.char("🦀"))) == ["", "a", "b", ""])
    #expect(try pieces(str("🦀a🦀b🦀").splitTerminator(.char("🦀"))) == ["", "a", "b"])
    #expect(try pieces(str("abc").split(.text(str("")))) == ["", "a", "b", "c", ""])
    #expect(try pieces(str("aaab").split(.text(str("aa")))) == ["", "ab"])
    #expect(try pieces(str("aaab").rsplit(.text(str("aa")))) == ["b", "a"])
    #expect(try pieces(str("").split(.char(","))) == [""])
    #expect(try pieces(str("").splitTerminator(.char(","))) == [])
}

@Test(.stdLocations) func aSplitIsLimitedAndSteppedFromEitherEnd() throws {
    #expect(try pieces(str("a,b,c,d").splitn(2, .char(","))) == ["a", "b,c,d"])
    #expect(try pieces(str("a,b,c,d").rsplitn(2, .char(","))) == ["d", "a,b,c"])
    #expect(try pieces(str("a,b").splitn(0, .char(","))) == [])
    #expect(try pieces(str("a\nb\n").splitInclusive(.char("\n"))) == ["a\n", "b\n"])
    #expect(try pieces(str("a\nb").splitInclusive(.char("\n"))) == ["a\n", "b"])
    #expect(try pieces(str("A.B.").rsplitTerminator(.char("."))) == ["B", "A"])
    #expect(try pieces(str("A..B..").rsplitTerminator(.text(str(".")))) == ["", "B", "", "A"])
    let split = str("a,b,c").split(.char(","))
    #expect(plain(try split.nextBack()) == "c")
    #expect(plain(try split.next()) == "a")
    #expect(try pieces(split) == ["b"])
    #expect(try hinted(str("a,b").split(.char(","))) == [0, nil])
}

@Test(.stdLocations) func aSplitHandsAClosureOnlyTheCharsItsStepsReach() throws {
    var handed: [Unicode.Scalar] = []
    let split = str("ab,cd").split(.predicate({ (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
        handed.append(character)
        return character == ","
    }))
    #expect(plain(try split.next()) == "ab")
    #expect(handed == ["a", "b", ","])
}

@Test(.stdLocations) func textIsSplitAtWhitespace() throws {
    #expect(try pieces(str(" a\t b\n c ").splitWhitespace()) == ["a", "b", "c"])
    #expect(try pieces(str("\u{feff}x\u{a0}y\u{3000}").splitWhitespace()) == ["\u{feff}x", "y"])
    #expect(plain(try str("a b  c ").splitWhitespace().last()) == "c")
    #expect(try pieces(str("   ").splitWhitespace()) == [])
}

@Test(.stdLocations) func matchesAreFoundWithWhereTheyStart() throws {
    #expect(try pieces(str("abXXabXab").matches(.text(str("ab")))) == ["ab", "ab", "ab"])
    let found = try taken(str("abXXabXab").matchIndices(.text(str("ab"))))
    #expect(found.map { (entry: (Swift.UInt, Str)) in entry.0 } == [0, 4, 7])
    #expect(try taken(str("aaa").matchIndices(.text(str("aa")))).map { (entry: (Swift.UInt, Str)) in entry.0 } == [0])
    #expect(try taken(str("aaa").rmatchIndices(.text(str("aa")))).map { (entry: (Swift.UInt, Str)) in entry.0 } == [1])
    #expect(try pieces(str("a1b22").rmatches(.predicate(digit))) == ["2", "2", "1"])
}

@Test(.stdLocations) func textIsSplitOnceAndReplaced() throws {
    let once = try str("key=value").splitOnce(.char("="))
    #expect(plain(once?.0) == "key")
    #expect(plain(once?.1) == "value")
    #expect(try str("key").splitOnce(.char("=")) == nil)
    let last = try str("a=b=c").rsplitOnce(.char("="))
    #expect(plain(last?.0) == "a=b")
    #expect(plain(last?.1) == "c")
    #expect(plain(try str("a-b-a").replace(.char("a"), str("x"))) == "x-b-x")
    #expect(plain(try str("ab").replace(.text(str("")), str("-"))) == "-a-b-")
    #expect(plain(try str("🦀a🦀b🦀").replacen(.char("🦀"), str("*"), 2)) == "*a*b🦀")
    var handed = 0
    _ = try str("aaaa").replacen(
        .predicate({ (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
            handed += 1
            return character == "a"
        }), str("b"), 2)
    #expect(handed == 2)
}

@Test(.stdLocations) func textIsTrimmedOfAPattern() throws {
    #expect(plain(try str("...hello...").trimMatches(.char("."))) == "hello")
    #expect(plain(try str("🦀a🦀b🦀").trimMatches(.char("🦀"))) == "a🦀b")
    #expect(plain(try str("xxx").trimMatches(.char("x"))) == "")
    #expect(plain(try str("xxabcxx").trimStartMatches(.char("x"))) == "abcxx")
    #expect(plain(try str("xxabcxx").trimEndMatches(.text(str("xx")))) == "xxabc")
    #expect(plain(try str("xxx").trimEndMatches(.text(str("xx")))) == "x")
    #expect(plain(try str("xxx").trimStartMatches(.text(str("")))) == "xxx")
    var handed: [Unicode.Scalar] = []
    let trimmed = try str("1a2").trimMatches(.predicate({ (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in
        handed.append(character)
        return Char.isAsciiDigit(character)
    }))
    #expect(plain(trimmed) == "a")
    #expect(handed == ["1", "a", "2"])
}

@Test(.stdLocations) func textIsRepeatedComparedAndCutAsRustDoes() throws {
    #expect(plain(try str("ab").repeat(3)) == "ababab")
    #expect(panicMessage { () throws(Panic) in _ = try str("ab").repeat(Swift.UInt.max) } == "capacity overflow")
    #expect(str("Rust").eqIgnoreAsciiCase(str("rUsT")))
    #expect(!str("é").eqIgnoreAsciiCase(str("É")))
    #expect(str("abc").isAscii())
    #expect(!str("é").isAscii())
    let halves = try str("a🦀z").splitAt(5)
    #expect(plain(halves.0) == "a🦀")
    #expect(plain(halves.1) == "z")
    #expect(panicMessage { () throws(Panic) in _ = try str("a🦀z").splitAt(2) }
        == "end byte index 2 is not a char boundary; it is inside '🦀' (bytes 1..5 of string)")
    #expect(str("a🦀z").splitAtChecked(7) == nil)
    let text = RustString(bytes: Array("héllo".utf8))
    #expect(plain(try text.splitOff(3, at: testPanicLocation)) == "llo")
    #expect(plain(text) == "hé")
    #expect(panicMessage { () throws(Panic) in _ = try text.splitOff(2, at: testPanicLocation) } == "assertion failed: self.is_char_boundary(at)")
    #expect(panicMessage { () throws(Panic) in _ = try RustString.withCapacity(Swift.UInt.max) } == "capacity overflow")
}

@Test(.stdLocations) func charsConvertAsRustsDo() {
    #expect(Char.fromU32(0xD7FF) == "\u{D7FF}")
    #expect(Char.fromU32(0xD800) == nil)
    #expect(Char.fromU32(0x11_0000) == nil)
    #expect(Char.lenUtf16("a") == 1)
    #expect(Char.lenUtf16("🦀") == 2)
    #expect(Char.isControl("\u{85}"))
    #expect(!Char.isControl(" "))
    #expect(Char.toAsciiUppercase("a") == "A")
    #expect(Char.toAsciiUppercase("é") == "é")
    #expect(Char.isAsciiHexdigit("F"))
    #expect(!Char.isAsciiGraphic(" "))
}
