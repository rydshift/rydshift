import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aRangeIsWrittenThroughItsEnds() throws {
    #expect(try debugged(ValueRange(Str("b"), Str("k")), ValueRange<Str>.Debug<Str.Debug>.self) == "\"b\"..\"k\"")
    #expect(
        try debugged(ValueRangeInclusive(Str("a"), Str("c")), ValueRangeInclusive<Str>.Debug<Str.Debug>.self)
            == "\"a\"..=\"c\"")
    #expect(try debugged(ValueRangeFrom(Str("a")), ValueRangeFrom<Str>.Debug<Str.Debug>.self) == "\"a\"..")
    #expect(try debugged(RustRangeTo<Int32>(2), RustRangeTo<Int32>.Debug<Integer<Int32>.Debug>.self) == "..2")
    #expect(
        try debugged(RustRangeToInclusive<Int32>(2), RustRangeToInclusive<Int32>.Debug<Integer<Int32>.Debug>.self)
            == "..=2")
    #expect(try debugged(RustRangeFull(), RustRangeFull.Debug.self) == "..")
    #expect(try debugged(RustRangeFrom<Int32>(1, .checked), RustRangeFrom<Int32>.Debug<Integer<Int32>.Debug>.self) == "1..")
}

@Test(.stdLocations) func aRangeOfValuesComparesItsEndsByTheirImpls() throws {
    let words = ValueRange(Str("b"), Str("k"))
    #expect(try ValueRange<Str>.RangeBounds.contains(words, Str("c"), Str.PartialOrd.self, Primitive<Str>.self, Str.PartialOrd.self, Primitive<Str>.self))
    #expect(!(try ValueRange<Str>.RangeBounds.contains(words, Str("k"), Str.PartialOrd.self, Primitive<Str>.self, Str.PartialOrd.self, Primitive<Str>.self)))
    #expect(!(try words.isEmpty(Str.PartialOrd.self)))
    #expect(try ValueRange(Str("k"), Str("b")).isEmpty(Str.PartialOrd.self))
    #expect(!(try ValueRangeInclusive(Str("b"), Str("b")).isEmpty(Str.PartialOrd.self)))
    let through = ValueRangeInclusive(Str("b"), Str("k"))
    #expect(try ValueRangeInclusive<Str>.RangeBounds.contains(through, Str("k"), Str.PartialOrd.self, Primitive<Str>.self, Str.PartialOrd.self, Primitive<Str>.self))
}

@Test(.stdLocations) func aRangeIsEqualAndHashedAsItsDerivesAre() throws {
    typealias Inclusive = RustRangeInclusive<UInt8>
    #expect(try Inclusive.PartialEq.eq(Inclusive(1, 3), Inclusive(1, 3), at: testPanicLocation))
    #expect(!(try Inclusive.PartialEq.eq(Inclusive(1, 3), Inclusive(1, 4), at: testPanicLocation)))
    #expect(try recorded(Inclusive(1, 2), Inclusive.Hash<Integer<UInt8>.Hash>.self) == ["[1]", "[2]", "[0]"])
    #expect(try recorded(RustRange<UInt8>(3, 4), RustRange<UInt8>.Hash<Integer<UInt8>.Hash>.self) == ["[3]", "[4]"])
    typealias Values = ValueRangeInclusive<UInt8>
    #expect(try recorded(Values(1, 2), Values.Hash<Integer<UInt8>.Hash>.self) == ["[1]", "[2]", "[0]"])
    #expect(try recorded(RustRangeTo<UInt8>(7), RustRangeTo<UInt8>.Hash<Integer<UInt8>.Hash>.self) == ["[7]"])
    #expect(try recorded(RustRangeFull(), RustRangeFull.Hash.self) == [])
    typealias Equal = ValueRange<Int32>.PartialEq<Integer<Int32>.PartialEq>
    #expect(try Equal.eq(ValueRange(1, 3), ValueRange(1, 3), at: testPanicLocation))
    #expect(!(try Equal.eq(ValueRange(1, 3), ValueRange(2, 3), at: testPanicLocation)))
    let cloned = try ValueRangeFrom<Int32>.Clone<Integer<Int32>.Clone>.clone(ValueRangeFrom(5), at: testPanicLocation)
    #expect(cloned.start == 5)
}

@Test(.stdLocations) func aRangeWithNoStartGivesItsEnds() throws {
    typealias Through = RustRangeToInclusive<UInt8>.RangeBounds
    if case .Unbounded = try Through.startBound(RustRangeToInclusive(7)) {} else { Issue.record("a start") }
    if case .Included(let end) = try Through.endBound(RustRangeToInclusive(7)) {
        #expect(end == 7)
    } else {
        Issue.record("no end of its own")
    }
    #expect(try RustRangeTo<UInt8>.RangeBounds.contains(RustRangeTo(3), 2, Integer<UInt8>.PartialOrd.self, Integer<UInt8>.PartialEq.self, Integer<UInt8>.PartialOrd.self, Integer<UInt8>.PartialEq.self))
    #expect(!(try RustRangeFull.RangeBounds<UInt8>.startBound(RustRangeFull()).isIncluded))
}

@Test(.stdLocations) func aDrainNamesWhatARangeWithNoStartDoes() throws {
    #expect(try RustRangeTo<Swift.UInt>(2).positions(5, at: testPanicLocation) == 0..<2)
    #expect(try RustRangeToInclusive<Swift.UInt>(2).positions(5, at: testPanicLocation) == 0..<3)
    #expect(try RustRangeFull().positions(5, at: testPanicLocation) == 0..<5)
    #expect(panicMessage { () throws(Panic) in _ = try RustRangeToInclusive<Swift.UInt>(5).positions(5, at: testPanicLocation) }
        == "range end index 5 out of range for slice of length 5")
}

@Test(.stdLocations) func textIsCutAtARangeHeldAsAValue() throws {
    let text = Str("abcd")
    #expect(try text.within(RustRange<Swift.UInt>(1, 3), at: testPanicLocation) == Str("bc"))
    let spent = RustRangeInclusive<Swift.UInt>(1, 2)
    _ = try spent.next()
    _ = try spent.next()
    #expect(try text.inclusive(spent, at: testPanicLocation) == text.getInclusive(spent))
    #expect(try text.inclusive(RustRangeInclusive<Swift.UInt>(1, 2), at: testPanicLocation) == Str("bc"))
    #expect(text.getInclusive(RustRangeInclusive<Swift.UInt>(1, 4)) == nil)
    #expect(panicMessage { () throws(Panic) in _ = try text.inclusive(RustRangeInclusive<Swift.UInt>(1, 4), at: testPanicLocation) }
        == "end byte index 4 is out of bounds for string of length 4")
    #expect(try text.bounded(.Excluded(0), .Included(2), at: testPanicLocation) == Str("bc"))
    #expect(text.getBounded(.Excluded(3), .Excluded(3)) == nil)
    #expect(panicMessage { () throws(Panic) in _ = try text.bounded(.Excluded(3), .Excluded(3), at: testPanicLocation) }
        == "range end index 3 out of range for slice of length 4")
}
