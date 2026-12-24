import Testing

@testable import RydshiftMirror

@Test func textMadeOfBytesLiesWhereTheBytesDo() throws {
    let vector = Vec<UInt8>(elements: Array("made of bytes".utf8))
    let first = vector.elementPlace(0, ElementRow(1, 1)).address
    guard case .ok(let text) = Str.placedFromUtf8(MutSlice(vector: vector)) else {
        Issue.record("the bytes are UTF-8")
        return
    }
    #expect(text.placedAt == first)
    let tail = Str(bytes: text.bytes.dropFirst(5))
    #expect(tail.placedAt == first + 5)
    let characters = Chars(tail)
    _ = try characters.next()
    #expect(characters.asStr().placedAt == first + 6)
    #expect(Str.placedFromUtf8Unchecked(MutSlice(vector: vector)).placedAt == first)
    guard case .Borrowed(let borrowed) = try Str.placedFromUtf8Lossy(MutSlice(vector: vector)) else {
        Issue.record("the bytes are UTF-8")
        return
    }
    #expect(borrowed.placedAt == first)
}

@Test func aRunOfValidBytesLiesWhereItsBytesDo() throws {
    let vector = Vec<UInt8>(elements: [0x61, 0xFF, 0x62])
    let first = vector.elementPlace(0, ElementRow(1, 1)).address
    let chunks = Str.placedUtf8Chunks(MutSlice(vector: vector))
    #expect(try chunks.next()?.valid().placedAt == first)
    #expect(try chunks.next()?.valid().placedAt == first + 2)
}

@Test func charIndicesGiveTheTextTheyHaveLeft() throws {
    let indices = CharIndices(str("añb"))
    _ = try indices.next()
    #expect(plain(indices.asStr()) == "ñb")
    #expect(indices.offset() == 1)
    _ = try indices.nextBack()
    #expect(plain(indices.asStr()) == "ñ")
    #expect(indices.offset() == 1)
}
