import Testing

@testable import RydshiftMirror

@Test func boxedTextOfBorrowedTextIsACopyOfItsOwn() throws {
    let text = RustString(bytes: Array("borrowed".utf8))
    let start = try #require(text.str.placedAt)
    let boxed = RustString.placedBoxedCopy(text.str)
    #expect(boxed.value == text.str)
    #expect(try #require(boxed.value.placedAt) != start)
    let viewed = try BoxOfText<ReadStr>.Placed.from(text.str)
    #expect(try #require(viewed.value.placedAt) != start)
}

@Test func aCloneOfBoxedTextLiesElsewhereAndAnEmptyOneNowhere() throws {
    let boxed = RustString.placedIntoBoxedStr(RustString(bytes: Array("boxed".utf8)))
    let start = try #require(boxed.value.placedAt)
    let copy = try RustString.BoxedTextClone.clone(boxed, at: StdLocations.current.library.boxCloneValue)
    #expect(copy.value == boxed.value)
    #expect(try #require(copy.value.placedAt) != start)
    #expect(boxed.value.placedAt == start)
    let empty = try RustString.BoxedTextClone.clone(
        Box(Str(bytes: [UInt8]()[...])), at: StdLocations.current.library.boxCloneValue)
    #expect(empty.value.placedAt == nil)
}

@Test func aStringOfBoxedTextLiesWhereTheBoxsTextDid() throws {
    let boxed = RustString.placedIntoBoxedStr(RustString(bytes: Array("kept".utf8)))
    let start = try #require(boxed.value.placedAt)
    let made = try RustString.OfBoxedText.from(boxed)
    #expect(made.str.placedAt == start)
    #expect(made.cap == 4)
}
