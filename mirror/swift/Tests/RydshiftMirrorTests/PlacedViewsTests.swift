import Testing

@testable import RydshiftMirror

@Test func operatingSystemTextOfTextGivesTextWhereTheTextLies() throws {
    let text = str("dir/stem.tar.gz")
    let start = try #require(text.placedAt)
    let path = OsStrs.placedOfText(text)
    #expect(OsStrs.placedToStr(path)?.placedAt == start)
    #expect(Paths.placedParent(path).flatMap(OsStrs.placedToStr)?.placedAt == start)
    let name = try #require(Paths.placedFileName(path))
    #expect(plain(OsStrs.placedToStr(name)) == "stem.tar.gz")
    #expect(OsStrs.placedToStr(name)?.placedAt == start + 4)
    #expect(Paths.placedFileStem(path).flatMap(OsStrs.placedToStr)?.placedAt == start + 4)
    #expect(Paths.placedFilePrefix(path).flatMap(OsStrs.placedToStr)?.placedAt == start + 4)
    let extended = try #require(Paths.placedExtension(path))
    #expect(plain(OsStrs.placedToStr(extended)) == "gz")
    #expect(OsStrs.placedToStr(extended)?.placedAt == start + 13)
    guard case .Borrowed(let lossy) = try OsStrs.placedToStringLossy(name) else {
        Issue.record("the name is UTF-8")
        return
    }
    #expect(lossy.placedAt == start + 4)
    guard case .ok(let tried) = OsStrs.placedTryIntoStr(path) else {
        Issue.record("the path is UTF-8")
        return
    }
    #expect(tried.placedAt == start)
}

@Test func aStringViewedGivesTextWhereItsBufferLies() throws {
    let owned = RustString(bytes: Array("a/b".utf8))
    let start = try #require(Str(bytes: owned.bytes[...]).placedAt)
    let path = OsStrs.placedOfString(owned)
    #expect(Paths.placedFileName(path).flatMap(OsStrs.placedToStr)?.placedAt == start + 2)
}

@Test func whatIsLeftOfAPathLiesWhereItDoes() throws {
    let text = str("a/b/c//")
    let start = try #require(text.placedAt)
    let path = OsStrs.placedOfText(text)
    guard case .ok(let stripped) = Paths.placedStripPrefix(path, OsStrs.ofText(str("a"))) else {
        Issue.record("the path starts with a")
        return
    }
    #expect(plain(OsStrs.placedToStr(stripped)) == "b/c")
    #expect(OsStrs.placedToStr(stripped)?.placedAt == start + 2)
    #expect(OsStrs.placedToStr(Paths.placedTrimPrefix(path, OsStrs.ofText(str("a/b"))))?.placedAt == start + 4)
    let trimmed = Paths.placedTrimTrailingSep(path)
    #expect(plain(OsStrs.placedToStr(trimmed)) == "a/b/c")
    #expect(OsStrs.placedToStr(trimmed)?.placedAt == start)
    let (before, after) = try OsStrs.placedSplitAt(path, 2)
    #expect(OsStrs.placedToStr(before)?.placedAt == start)
    #expect(OsStrs.placedToStr(after)?.placedAt == start + 2)
}

@Test func theComponentsAndAncestorsOfAPathLieWhereTheyDo() throws {
    let text = str("/dir/name")
    let start = try #require(text.placedAt)
    let path = OsStrs.placedOfText(text)
    let components = Paths.placedComponents(path)
    _ = components.step()
    guard case .Normal(let directory) = components.step() else {
        Issue.record("the path names a directory")
        return
    }
    #expect(OsStrs.placedToStr(directory)?.placedAt == start + 1)
    #expect(OsStrs.placedToStr(components.copied().asPath())?.placedAt == start + 5)
    let parts = Paths.placedIter(path)
    _ = try parts.next()
    let named = try parts.next()
    #expect(named.flatMap(OsStrs.placedToStr)?.placedAt == start + 1)
    let ancestors = Paths.placedAncestors(path)
    _ = try ancestors.next()
    let above = try #require(try ancestors.next())
    #expect(plain(OsStrs.placedToStr(above)) == "/dir")
    #expect(OsStrs.placedToStr(above)?.placedAt == start)
}

@Test func aRootComponentViewsTheSameStorageEachTime() {
    let first = PathComponent.RootDir.asOsStr()
    let second = PathComponent.RootDir.asOsStr()
    #expect(OsStrs.toStr(first)?.placedAt == OsStrs.toStr(second)?.placedAt)
    #expect(OsStrs.toStr(PathComponent.ParentDir.asOsStr())?.placedAt != OsStrs.toStr(first)?.placedAt)
}

@Test func aViewOfNoTextGivesTheTextOfItsOwnBytes() {
    let buffer = OsStrs.made(Array("x/y".utf8))
    #expect(OsStrs.placedToStr(buffer)?.placedAt == Str(bytes: buffer.elements[...]).placedAt)
    #expect(OsStrs.placedToStr(OsStrs.made([0x66, 0xFF])) == nil)
}

@Test func theTextOfACStringLiesWhereTheBytesItWasMadeOfDo() throws {
    let vector = Vec<UInt8>(elements: [0x68, 0x69, 0x00])
    let first = vector.elementPlace(0, ElementRow(1, 1)).address
    guard case .ok(let text) = CStrs.placedFromBytesWithNul(MutSlice(vector: vector)) else {
        Issue.record("the bytes end with their one nul")
        return
    }
    guard case .ok(let made) = CStrs.placedToStr(text) else {
        Issue.record("the bytes are UTF-8")
        return
    }
    #expect(plain(made) == "hi")
    #expect(made.placedAt == first)
    let until = Vec<UInt8>(elements: [0x61, 0x00, 0x62])
    let at = until.elementPlace(0, ElementRow(1, 1)).address
    guard case .ok(let cut) = CStrs.placedFromBytesUntilNul(MutSlice(vector: until)),
        case .Borrowed(let lossy) = try CStrs.placedToStringLossy(cut)
    else {
        Issue.record("the bytes hold a nul")
        return
    }
    #expect(lossy.placedAt == at)
    let interior = Vec<UInt8>(elements: [0x61, 0x00, 0x62])
    guard case .err = CStrs.placedFromBytesWithNul(MutSlice(vector: interior)) else {
        Issue.record("an interior nul is refused")
        return
    }
}

@Test func operatingSystemTextOfBytesGivesTextWhereTheyLie() {
    let vector = Vec<UInt8>(elements: Array("abc".utf8))
    let first = vector.elementPlace(0, ElementRow(1, 1)).address
    let viewed = OsStrs.placedFromBytes(MutSlice(vector: vector))
    #expect(OsStrs.placedToStr(viewed)?.placedAt == first)
}
