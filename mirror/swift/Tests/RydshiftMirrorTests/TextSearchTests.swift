import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func textIsSearchedForFromTheBack() {
    #expect(str("ababa").rfind(str("ba")) == 3)
    #expect(str("ababa").rfind(str("ab")) == 2)
    #expect(str("aaa").rfind(str("aa")) == 1)
    #expect(str("ab").rfind(str("abc")) == nil)
    #expect(str("héllo").rfind(str("")) == 6)
    #expect(str("").rfind(str("")) == 0)
    #expect(str("aéaé").rfind("é") == 4)
    #expect(str("a🦀b🦀").rfind("🦀") == 6)
    #expect(str("abc").rfind("é") == nil)
    // A text that starts inside another counts from its own start.
    let tail = Str(bytes: ArraySlice(Array("xxaba".utf8))[2...])
    #expect(tail.rfind(str("a")) == 2)
    #expect(tail.find(str("b")) == 1)
    #expect(str("héllo").find(str("")) == 0)
}

@Test(.stdLocations) func aClosureIsHandedEachCharTheSearchReaches() throws {
    var handed: [Unicode.Scalar] = []
    let last = try str("aé1bc").rfind { (character: Unicode.Scalar) throws(Panic) in
        handed.append(character)
        return character == "1"
    }
    #expect(last == 3)
    #expect(handed == ["c", "b", "1"])
    handed = []
    let first = try str("xéy1").find { (character: Unicode.Scalar) throws(Panic) in
        handed.append(character)
        return character == "1"
    }
    #expect(first == 4)
    #expect(handed == ["x", "é", "y", "1"])
    #expect(try str("abc").rfind { (character: Unicode.Scalar) throws(Panic) in character == "z" } == nil)
    #expect(try str("abc").contains { (character: Unicode.Scalar) throws(Panic) in character == "b" })
    #expect(try !str("abc").contains { (character: Unicode.Scalar) throws(Panic) in character == "z" })
    #expect(
        panicked { () throws(Panic) in
            try str("ab").find { (_: Unicode.Scalar) throws(Panic) -> Swift.Bool in try Panics.raise("judged", at: testPanicLocation) }
        } == "judged")
}

@Test(.stdLocations) func aClosureJudgesOnlyTheCharAtTheEndItMatches() throws {
    let accented = { (character: Unicode.Scalar) throws(Panic) -> Swift.Bool in character == "é" }
    #expect(try str("été").startsWith(accented))
    #expect(try str("été").endsWith(accented))
    #expect(try !str("tét").startsWith(accented))
    #expect(try plain(str("été").stripPrefix(accented)) == "té")
    #expect(try plain(str("été").stripSuffix(accented)) == "ét")
    #expect(try plain(str("tét").stripSuffix(accented)) == nil)
    let uncalled = { (_: Unicode.Scalar) throws(Panic) -> Swift.Bool in try Panics.raise("called", at: testPanicLocation) }
    #expect(try !str("").startsWith(uncalled))
    #expect(try !str("").endsWith(uncalled))
    #expect(try plain(str("").stripPrefix(uncalled)) == nil)
}

@Test(.stdLocations) func bytesAreTheTextsUTF8FromEitherEnd() throws {
    let bytes = Elements(str("éA").bytes, .coercible)
    #expect(try hinted(bytes) == [3, 3])
    #expect(bytes.trustedLen)
    #expect(bytes.access == .coercible)
    #expect(!bytes.sideEffects)
    #expect(try bytes.next() == 0xC3)
    #expect(try bytes.nextBack() == 0x41)
    #expect(try bytes.len() == 1)
    #expect(try bytes.next() == 0xA9)
    #expect(try bytes.next() == nil)
    // A text that starts inside another reads from its own start.
    let tail = Elements(Str(bytes: ArraySlice(Array("xxé".utf8))[2...]).bytes, .coercible)
    #expect(try taken(tail) == [0xC3, 0xA9])
    #expect(try Elements(str("héllo").bytes, .coercible).nth(2) == 0xA9)
    #expect(try Elements(str("héllo").bytes, .coercible).count() == 6)
    #expect(try Elements(str("héllo").bytes, .coercible).last() == 0x6F)
}
