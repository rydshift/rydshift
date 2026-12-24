import Testing

@testable import RydshiftMirror

/// Text that spans the whole of an array, whose storage `Array` of it would share.
private func whole(_ text: String) -> Str {
    Str(bytes: Array(text.utf8)[...])
}

/// A crate that places no text cannot tell a string sharing the text's storage from a copy, so
/// the plain conversions share it.
@Test func aStringOfBorrowedTextSharesItsStorageWhereNoTextIsPlaced() throws {
    let text = whole("borrowed")
    let start = try #require(text.placedAt)
    let made = RustString(text)
    #expect(made.str == text)
    #expect(made.cap == 8)
    #expect(made.str.placedAt == start)
    #expect(try Str.ToOwned.toOwned(text).str.placedAt == start)
    #expect(try Str.Display._toString(text).str.placedAt == start)
}

@Test func aStringOfBorrowedTextHasStorageOfItsOwnWhereTextIsPlaced() throws {
    let text = whole("borrowed")
    let start = try #require(text.placedAt)
    let made = RustString(ownedCopyOf: text)
    #expect(made.str == text)
    #expect(made.cap == 8)
    #expect(try #require(made.str.placedAt) != start)
    let owned = try Str.PlacedToOwned.toOwned(text)
    #expect(owned.str == text)
    #expect(try #require(owned.str.placedAt) != start)
    let shown = try Str.PlacedDisplay._toString(text)
    #expect(shown.str == text)
    #expect(try #require(shown.str.placedAt) != start)
    let converted = try StringOfText<ReadStr>.Placed.from(text)
    #expect(converted.str == text)
    #expect(try #require(converted.str.placedAt) != start)
    guard case .ok(let parsed) = RustString.placedFromStr(text) else {
        Issue.record("a string's `FromStr` failed")
        return
    }
    #expect(parsed.str == text)
    #expect(try #require(parsed.str.placedAt) != start)
}

@Test func aBorrowedCowMadeAStringHasStorageOfItsOwnWhereTextIsPlaced() throws {
    let text = whole("cow")
    let start = try #require(text.placedAt)
    #expect(Cow<Str, RustString>.Borrowed(text).intoString().str.placedAt == start)
    let owned = Cow<Str, RustString>.Borrowed(text).placedIntoString()
    #expect(owned.str == text)
    #expect(owned.cap == 3)
    #expect(try #require(owned.str.placedAt) != start)
    let converted = try StringOfCow.Placed.from(.Borrowed(text))
    #expect(try #require(converted.str.placedAt) != start)
    let boxed = try BoxOfCowText.Placed.from(.Borrowed(text))
    #expect(boxed.value == text)
    #expect(try #require(boxed.value.placedAt) != start)
}

@Test func anOwnedCowMadeAStringKeepsItsString() throws {
    let string = RustString(ownedCopyOf: whole("owned"))
    let start = try #require(string.str.placedAt)
    let kept = Cow<Str, RustString>.Owned(string).placedIntoString()
    #expect(kept === string)
    #expect(kept.str.placedAt == start)
}

@Test func aCloneOfAStringSharesItsStorageWhereNoTextIsPlaced() throws {
    let source = RustString(whole("cloned"))
    let start = try #require(source.str.placedAt)
    let cloned = try RustString.Clone.clone(source, at: StdLocations.current.library.cloneFromClone)
    #expect(cloned.str == source.str)
    #expect(cloned.cap == 6)
    #expect(cloned.str.placedAt == start)
}

@Test func aCloneOfAStringHasStorageOfItsOwnWhereTextIsPlaced() throws {
    let source = RustString(whole("cloned"))
    let start = try #require(source.str.placedAt)
    let cloned = try RustString.PlacedClone.clone(source, at: StdLocations.current.library.cloneFromClone)
    #expect(cloned.str == source.str)
    #expect(cloned.cap == 6)
    #expect(try #require(cloned.str.placedAt) != start)
    #expect(source.str.placedAt == start)
    let shown = try RustString.PlacedDisplay._toString(source)
    #expect(shown.str == source.str)
    #expect(try #require(shown.str.placedAt) != start)
}

@Test func aPlacedCloneFromKeepsTheTargetsRoom() throws {
    var target = try RustString.withCapacity(16)
    try target.pushStr(whole("old"))
    try RustString.PlacedClone.cloneFrom(&target, RustString(whole("new")), at: StdLocations.current.library.cloneFromClone)
    #expect(target.str == whole("new"))
    #expect(target.cap == 16)
}

@Test func emptyTextMadeAStringHasNoStorage() throws {
    #expect(RustString(whole("")).str.placedAt == nil)
    #expect(RustString(ownedCopyOf: whole("")).str.placedAt == nil)
    let location = StdLocations.current.library.cloneFromClone
    #expect(try RustString.Clone.clone(RustString(), at: location).str.placedAt == nil)
    #expect(try RustString.PlacedClone.clone(RustString(), at: location).str.placedAt == nil)
}

@Test func boxedTextMadeAStringKeepsTheBoxsBuffer() throws {
    let boxed = Box(whole("boxed"))
    let start = try #require(boxed.value.placedAt)
    #expect(RustString.intoString(boxed).str.placedAt == start)
}
