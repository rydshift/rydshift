import Testing

@testable import RydshiftMirror

private func spliced<Bounds: SliceBounds>(_ text: Swift.String, _ range: Bounds, _ with: Swift.String) throws(Panic) -> Swift.String {
    let string = RustString(bytes: Array(text.utf8))
    try string.replaceRange(range, Str(bytes: Array(with.utf8)[...]), at: testPanicLocation)
    return Swift.String(decoding: string.bytes, as: UTF8.self)
}

@Test(.stdLocations) func aStringRangeIsReplacedWithTextOfAnyLength() throws {
    #expect(try spliced("α is alpha", RustRangeTo<Swift.UInt>(2), "A") == "A is alpha")
    #expect(try spliced("abc", RustRangeInclusive<Swift.UInt>(1, 2), "") == "a")
    #expect(try spliced("abc", RustRangeFrom<Swift.UInt>(3, .checked), "!") == "abc!")
    #expect(try spliced("ab", RustRange<Swift.UInt>(1, 1), "-") == "a-b")
    #expect(try spliced("ab", RustRangeFull(), "") == "")
}

@Test(.stdLocations) func aSplicedStringGrowsAsReservingTheGrowthDoesAndKeepsItsRoomWhenItShrinks() throws {
    let string = RustString(Str("ab"))
    try string.replaceRange(RustRange<Swift.UInt>(1, 1), Str("-inserted-"), at: testPanicLocation)
    #expect(string.bytes == Array("a-inserted-b".utf8))
    #expect(string.cap == 12)
    try string.replaceRange(RustRange<Swift.UInt>(1, 11), Str(""), at: testPanicLocation)
    #expect(string.bytes == Array("ab".utf8))
    #expect(string.cap == 12)
}

@Test(.stdLocations) func aSpliceChecksItsRangeThenThatEachEndIsACharacterBoundary() {
    #expect(panicMessage { () throws(Panic) in _ = try spliced("aβc", RustRange<Swift.UInt>(2, 3), "b") } == "start of range should be a character boundary")
    #expect(panicMessage { () throws(Panic) in _ = try spliced("aβc", RustRange<Swift.UInt>(0, 2), "b") } == "end of range should be a character boundary")
    #expect(panicMessage { () throws(Panic) in _ = try spliced("abc", RustRange<Swift.UInt>(1, 4), "b") } == "range end index 4 out of range for slice of length 3")
    #expect(panicMessage { () throws(Panic) in _ = try spliced("abc", RustRange<Swift.UInt>(2, 1), "b") } == "slice index starts at 2 but ends at 1")
}

@Test func aStringIsBoxedAsTheTextItHoldsAndUnboxedWithRoomForExactlyIt() throws {
    let roomy = try RustString.withCapacity(32)
    roomy.bytes = Array("boxed".utf8)
    let boxed = roomy.intoBoxedStr()
    #expect(boxed.value == Str("boxed"))
    let unboxed = RustString.intoString(boxed)
    #expect(unboxed.bytes == Array("boxed".utf8))
    #expect(unboxed.cap == 5)
}

@Test func bytesAreComparedWithAsciiLettersFoldedAndEveryOtherByteAsItIs() {
    let same = { (left: Swift.String, right: Swift.String) in
        Slices<UInt8>.eqIgnoreAsciiCase(Array(left.utf8)[...], Array(right.utf8)[...])
    }
    #expect(same("Content-Type", "content-type"))
    #expect(!same("abc", "ab"))
    #expect(!same("Été", "éTé"))
    #expect(!same("[@`{", "{`@["))
    #expect(same("Zz", "zZ"))
}
