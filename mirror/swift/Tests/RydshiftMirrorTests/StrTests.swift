import Testing

@testable import RydshiftMirror

/// The text of a `str` of the runtime's, where there is one.
func plain(_ text: Str?) -> Swift.String? {
    text.map { (text: Str) in Swift.String(decoding: text.bytes, as: UTF8.self) }
}

@Test(.stdLocations) func textIsStrippedOfAPatternAtEitherEnd() {
    #expect(plain(str("rust").stripPrefix("r")) == "ust")
    #expect(plain(str("rust").stripPrefix(str("ru"))) == "st")
    #expect(plain(str("rust").stripPrefix("x")) == nil)
    #expect(plain(str("été").stripSuffix("é")) == "ét")
    #expect(plain(str("été").stripSuffix(str(""))) == "été")
}

@Test(.stdLocations) func textIsSearchedByASetOfCharacters() throws {
    let choices: ArraySlice<Unicode.Scalar> = ["b", "é"]
    #expect(try str("aébc").find(choices) == 1)
    #expect(try str("aébc").rfind(choices) == 3)
    #expect(try str("aébc").contains(choices))
    #expect(!(try str("aébc").startsWith(choices)))
    #expect(try str("aéb").endsWith(choices))
    #expect(plain(try str("ébc").stripPrefix(choices)) == "bc")
    #expect(plain(try str("ab").stripSuffix(choices)) == "a")
}

@Test(.stdLocations) func textIsInsertedWhereACharStarts() throws {
    #expect(str("é").isCharBoundary(0))
    #expect(!str("é").isCharBoundary(1))
    #expect(str("é").isCharBoundary(2))
    #expect(!str("é").isCharBoundary(3))
    let text = RustString(str("ac"))
    try text.insert(1, "b", at: testPanicLocation)
    try text.insertStr(0, str(">> "), at: testPanicLocation)
    #expect(plain(text) == ">> abc")
    let accented = RustString(str("é"))
    #expect(
        panicked { () throws(Panic) in try accented.insert(1, "x", at: testPanicLocation) }
            == "assertion failed: self.is_char_boundary(idx)")
}

@Test(.stdLocations) func textIsCutWhereACharStarts() throws {
    let text = RustString(str("aé"))
    #expect(text.pop() == "é")
    #expect(plain(text) == "a")
    try text.truncate(5, at: testPanicLocation)
    #expect(plain(text) == "a")
    let accented = RustString(str("é"))
    #expect(
        panicked { () throws(Panic) in try accented.truncate(1, at: testPanicLocation) }
            == "assertion failed: self.is_char_boundary(new_len)")
    try accented.truncate(0, at: testPanicLocation)
    #expect(accented.pop() == nil)
}

/// A character and the byte it starts at, as text Swift compares.
func placed(_ item: (Swift.UInt, Unicode.Scalar)?) -> Swift.String? {
    item.map { (character: (Swift.UInt, Unicode.Scalar)) in "\(character.0) \(character.1)" }
}

/// What `indices` gives from the front, each as `placed` writes it.
func allPlaced(_ indices: CharIndices) throws -> [Swift.String?] {
    try taken(indices).map { (character: (Swift.UInt, Unicode.Scalar)) in placed(character) }
}

@Test(.stdLocations) func charIndicesCountInBytes() throws {
    let indices = CharIndices(str("aé€😀"))
    #expect(try allPlaced(indices) == ["0 a", "1 é", "3 €", "6 😀"])
    #expect(try placed(indices.next()) == nil)
    #expect(indices.offset() == 10)
    // A text that starts inside another counts from its own start.
    let tail = Str(bytes: ArraySlice(Array("xxaé".utf8))[2...])
    #expect(try allPlaced(CharIndices(tail)) == ["0 a", "1 é"])
}

@Test(.stdLocations) func charIndicesMeetFromEitherEnd() throws {
    let indices = CharIndices(str("aé€😀"))
    #expect(try placed(indices.next()) == "0 a")
    #expect(try placed(indices.nextBack()) == "6 😀")
    #expect(try placed(indices.nextBack()) == "3 €")
    #expect(indices.offset() == 1)
    #expect(try placed(indices.next()) == "1 é")
    #expect(try placed(indices.next()) == nil)
    #expect(try placed(indices.nextBack()) == nil)
    #expect(indices.offset() == 3)
}

@Test(.stdLocations) func charIndicesHintAndOffsetAsRustsDo() throws {
    let indices = CharIndices(str("a楽"))
    #expect(try hinted(indices) == [1, 4])
    #expect(indices.offset() == 0)
    #expect(try placed(indices.next()) == "0 a")
    #expect(try hinted(indices) == [1, 3])
    #expect(indices.offset() == 1)
    #expect(try placed(indices.next()) == "1 楽")
    #expect(try hinted(indices) == [0, 0])
    #expect(indices.offset() == 4)
    #expect(try placed(indices.next()) == nil)
    #expect(indices.offset() == 4)
    #expect(try hinted(CharIndices(str("aé€😀"))) == [3, 10])
}

@Test(.stdLocations) func charIndicesCountAndTakeTheLast() throws {
    #expect(try CharIndices(str("aé€😀")).count() == 4)
    #expect(try placed(CharIndices(str("aé€😀")).last()) == "6 😀")
    #expect(try placed(CharIndices(str("")).last()) == nil)
    let walked = CharIndices(str("héllo"))
    _ = try walked.nextBack()
    #expect(try placed(walked.last()) == "4 l")
}

@Test(.stdLocations) func textKeepsTheCharsRetainKeeps() throws {
    let text = RustString(str("héllo wörld"))
    var handed: [Unicode.Scalar] = []
    try text.retain { (character: Unicode.Scalar) throws(Panic) in
        handed.append(character)
        return character != "l"
    }
    #expect(plain(text) == "héo wörd")
    #expect(handed == Array("héllo wörld".unicodeScalars))
    let empty = RustString()
    try empty.retain { (_: Unicode.Scalar) throws(Panic) -> Swift.Bool in
        try Panics.raise("called", at: testPanicLocation)
    }
    #expect(plain(empty) == "")
}

@Test(.stdLocations) func aPanicOfRetainLeavesWhatRustsGuardLeaves() {
    // Before a char is rejected nothing is written, so the text is whole.
    let untouched = RustString(str("aéc"))
    #expect(
        panicked { () throws(Panic) in
            try untouched.retain { (character: Unicode.Scalar) throws(Panic) in
                if character == "c" { try Panics.raise("keep", at: testPanicLocation) }
                return true
            }
        } == "keep")
    #expect(plain(untouched) == "aéc")
    // After one is, the text is cut to what was kept, the rest dropped.
    let cut = RustString(str("aXéyz"))
    #expect(
        panicked { () throws(Panic) in
            try cut.retain { (character: Unicode.Scalar) throws(Panic) in
                if character == "y" { try Panics.raise("keep", at: testPanicLocation) }
                return character != "X"
            }
        } == "keep")
    #expect(plain(cut) == "aé")
}

@Test(.stdLocations) func textIsJoinedBehindItsSeparator() throws {
    let words: ArraySlice<Str> = [str("a"), str("é"), str("")]
    #expect(try plain(Str.join(words, str(", "))) == "a, é, ")
    let owned: ArraySlice<RustString> = [RustString(str("x")), RustString(str("y"))]
    #expect(try plain(Str.join(owned, str(""))) == "xy")
    #expect(try plain(Str.joinBorrowed(owned, str("/"), RustString.AsStr.self)) == "x/y")
    #expect(try plain(Str.concatBorrowed(owned, RustString.AsStr.self)) == "xy")
    #expect(try plain(Str.join(ArraySlice<Str>(), str("-"))) == "")
    let single: ArraySlice<Str> = [str("one")]
    #expect(try plain(Str.join(single, str("-"))) == "one")
}
