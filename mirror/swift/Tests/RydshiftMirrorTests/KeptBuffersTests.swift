import Testing

@testable import RydshiftMirror

/// Where the elements of `vector` lie.
private func elements(_ vector: Vec<UInt8>) -> Swift.UInt {
    vector.elementPlace(0, ElementRow(1, 1)).address
}

/// A vector of `bytes` with room for exactly them.
private func bytes(_ bytes: [UInt8]) -> Vec<UInt8> {
    Vec(elements: bytes, growth: .bytes, cap: Swift.UInt(bytes.count))
}

@Test func aStringsBytesLieWhereItsTextDidAndTheStringMadeOfThemAgain() throws {
    let text = RustString(bytes: Array("kept text".utf8))
    let start = try #require(text.str.placedAt)
    let vector = RustString.placedIntoBytes(text)
    #expect(elements(vector) == start)
    guard case .ok(let again) = RustString.placedFromUtf8(vector) else {
        Issue.record("the bytes are UTF-8")
        return
    }
    #expect(again.str.placedAt == start)
    #expect(elements(try StringIntoVec.Placed.from(again)) == start)
}

@Test func textMadeOfAVectorLiesWhereItsElementsDid() throws {
    let vector = Vec(elements: Array("kept".utf8), growth: .bytes, cap: 9)
    let start = elements(vector)
    let text = RustString.placedFromUtf8Unchecked(vector)
    #expect(text.cap == 9)
    #expect(text.str.placedAt == start)
    #expect(Str(bytes: text.str.bytes.dropFirst()).placedAt == start + 1)
}

@Test func bytesThatAreNoTextAreGivenBackWhereTheyLie() throws {
    let vector = bytes([0x6B, 0xFF])
    let start = elements(vector)
    guard case .err(let error) = RustString.placedFromUtf8(vector) else {
        Issue.record("the bytes are no UTF-8")
        return
    }
    #expect(error.intoBytes() === vector)
    #expect(elements(error.intoBytes()) == start)
}

@Test func aStringMadeOfAVectorLiesElsewhereOnceItGrows() throws {
    let text = try #require(RustString.placedFromUtf8(bytes([0x61])).ok())
    let start = try #require(text.str.placedAt)
    try text.pushStr(str(String(repeating: "b", count: 64)))
    #expect(text.str.placedAt != start)
}

@Test func aStringBoxedAndUnboxedLiesWhereItsTextDid() throws {
    let vector = bytes(Array("boxed".utf8))
    let start = elements(vector)
    let text = RustString.placedFromUtf8Unchecked(vector)
    let boxed = RustString.placedIntoBoxedStr(text)
    #expect(boxed.value.placedAt == start)
    #expect(RustString.placedIntoString(boxed).str.placedAt == start)
}

@Test func operatingSystemTextOfAStringLiesWhereItsTextDid() throws {
    let text = RustString(bytes: Array("dir/kept".utf8))
    let start = try #require(text.str.placedAt)
    let os = OsStrs.placedFromString(text)
    #expect(OsStrs.placedToStr(os)?.placedAt == start)
    #expect(elements(os) == start)
    let unboxed = OsStrs.fromBoxed(OsStrs.intoBoxed(os))
    #expect(OsStrs.placedToStr(unboxed)?.placedAt == start)
    guard case .ok(let again) = OsStrs.placedIntoString(unboxed) else {
        Issue.record("the text is UTF-8")
        return
    }
    #expect(again.str.placedAt == start)
}

@Test func operatingSystemTextThatIsNoUtf8IsGivenBackAsItWas() throws {
    let vector = bytes([0x6F, 0xFF])
    let start = elements(vector)
    guard case .err(let same) = OsStrs.placedIntoString(vector) else {
        Issue.record("the bytes are no UTF-8")
        return
    }
    #expect(same === vector)
    #expect(elements(same) == start)
}

@Test func aCStringsBytesLieWhereTheVectorItWasMadeOfDid() throws {
    let vector = bytes(Array("c text\0".utf8))
    let start = elements(vector)
    guard case .ok(let text) = CStrs.placedFromVecWithNul(vector) else {
        Issue.record("the bytes end with their only nul")
        return
    }
    guard case .ok(let viewed) = CStrs.placedToStr(text) else {
        Issue.record("the C string is UTF-8")
        return
    }
    #expect(viewed.placedAt == start)
    let content = CStrs.placedIntoBytes(text)
    #expect(content.elements == Array("c text".utf8))
    #expect(elements(content) == start)
    #expect(elements(CStrs.placedIntoBytesWithNul(text)) == start)
    #expect(elements(try CStrs.PlacedIntoVec.from(text)) == start)
    guard case .ok(let made) = CStrs.placedIntoString(text) else {
        Issue.record("the C string is UTF-8")
        return
    }
    #expect(made.str.placedAt == start)
}

@Test func aCStringThatIsNoUtf8IsGivenBackWhereItLies() throws {
    let vector = bytes([0x63, 0xFF, 0])
    let start = elements(vector)
    guard case .ok(let text) = CStrs.placedFromVecWithNul(vector) else {
        Issue.record("the bytes end with their only nul")
        return
    }
    guard case .err(let error) = CStrs.placedIntoString(text) else {
        Issue.record("the C string is no UTF-8")
        return
    }
    #expect(error.inner.elements == [0x63, 0xFF, 0])
    #expect(elements(CStrs.placedIntoBytesWithNul(error.inner)) == start)
}
