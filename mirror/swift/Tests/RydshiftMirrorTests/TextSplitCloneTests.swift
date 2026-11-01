import Testing

@testable import RydshiftMirror

@Test func aClonedSplitSearchesOnFromWhereItWas() throws {
    let words = str("héllo wörld foo").split(.char(" "))
    #expect(plain(try words.next()) == "héllo")
    let cloned = try StrSplit.Clone.clone(words)
    #expect(try pieces(cloned) == ["wörld", "foo"])
    #expect(try pieces(words) == ["wörld", "foo"])
}

// A split by text is stepped from the front alone: its searcher is no `DoubleEndedSearcher`.
@Test func aClonedSplitByTextSearchesOnFromWhereItWas() throws {
    let split = str("a--b--c").split(.text(str("--")))
    #expect(plain(try split.next()) == "a")
    let cloned = try StrSplit.Clone.clone(split)
    #expect(plain(try split.next()) == "b")
    #expect(try pieces(cloned) == ["b", "c"])
    #expect(try pieces(split) == ["c"])
}

@Test func aClonedSplitByNoTextKeepsWhichStepMatchesNext() throws {
    let split = str("ab").split(.text(str("")))
    #expect(plain(try split.next()) == "")
    let cloned = try StrSplit.Clone.clone(split)
    #expect(try pieces(cloned) == ["a", "b", ""])
    #expect(try pieces(split) == ["a", "b", ""])
}

@Test func aClonedLimitedSplitKeepsWhatIsLeftOfItsLimit() throws {
    let split = str("a,b,c,d").splitn(3, .char(","))
    #expect(plain(try split.next()) == "a")
    let cloned = try StrSplit.Clone.clone(split)
    #expect(try pieces(cloned) == ["b", "c,d"])
    #expect(try pieces(split) == ["b", "c,d"])
}

@Test func aClonedSplitAtWhitespaceClonesTheSplitItFilters() throws {
    let words = str(" a b  c").splitWhitespace()
    #expect(plain(try words.next()) == "a")
    let cloned = try SplitWhitespace.Clone.clone(words)
    #expect(try pieces(cloned) == ["b", "c"])
    #expect(try pieces(words) == ["b", "c"])
}
