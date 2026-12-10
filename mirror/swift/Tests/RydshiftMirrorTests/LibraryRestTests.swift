import Testing

@testable import RydshiftMirror

@Test func anRcUnwrapsWhereItIsTheOneStrongReference() throws {
    let first = Rc(Int32(5))
    let second = try Rc<Int32>.Clone.clone(first, at: testPanicLocation)
    guard case .err(let kept) = Rc.tryUnwrap(first) else {
        Issue.record("a shared value was unwrapped")
        return
    }
    #expect(Rc.strongCount(kept) == 2)
    try kept.release()
    guard case .ok(let value) = Rc.tryUnwrap(second) else {
        Issue.record("the last reference did not unwrap")
        return
    }
    #expect(value == 5)
}

@Test func aWeakCountsWhileAStrongReferenceHoldsTheValue() throws {
    let held = Rc(Int32(1))
    let weak = Rc.downgrade(held)
    let again = Rc.downgrade(held)
    #expect(Weak.strongCount(weak) == 1 && Weak.weakCount(weak) == 2)
    try held.release()
    #expect(Weak.strongCount(again) == 0 && Weak.weakCount(again) == 0)
    #expect(Weak<Int32>.strongCount(Weak()) == 0 && Weak<Int32>.weakCount(Weak()) == 0)
}

@Test func aResultTestsInspectsAndCombinesWhatItHolds() throws {
    let ok: RustResult<Int32, Str> = .ok(3)
    let err: RustResult<Int32, Str> = .err(Str("no"))
    #expect(try ok.isOkAnd { (value: Int32) in value > 2 })
    #expect(try !err.isOkAnd { (value: Int32) in value > 2 })
    #expect(try err.isErrAnd { (error: Str) in error == Str("no") })
    #expect(try ok.mapOr(0) { (value: Int32) in value * 2 } == 6)
    #expect(try err.mapOr(0) { (value: Int32) in value * 2 } == 0)
    #expect(try err.mapOrElse({ (_: Str) in Int32(-1) }, { (value: Int32) in value }) == -1)
    var seen: [Int32] = []
    _ = try ok.inspect { (value: Int32) in seen.append(value) }.inspectErr { (_: Str) in seen.append(0) }
    #expect(seen == [3])
    guard case .ok(let other) = ok.and(RustResult<Str, Str>.ok(Str("x"))), other == Str("x") else {
        Issue.record("`and` of a value did not give the other result")
        return
    }
    guard case .ok(1) = err.or(RustResult<Int32, Int32>.ok(1)) else {
        Issue.record("`or` of an error did not give the other result")
        return
    }
    #expect(
        ok.unwrapUnchecked(at: testPanicLocation) == 3
            && err.unwrapErrUnchecked(at: testPanicLocation) == Str("no"))
    let nested: RustResult<RustResult<Int32, Str>, Str> = .ok(.ok(2))
    guard case .ok(2) = nested.flatten() else {
        Issue.record("a nested result did not flatten")
        return
    }
}

@Test func anOptionInspectsAndCombinesWhatItHolds() throws {
    var seen: [Int32] = []
    _ = try Int32?(4).inspect { (value: Int32) in seen.append(value) }
    _ = try Int32?.none.inspect { (value: Int32) in seen.append(value) }
    #expect(seen == [4])
    #expect(Int32?(4).and(Str("b")) == Str("b") && Int32?.none.and(Str("b")) == nil)
    #expect(Int32?(4).unwrapUnchecked(at: testPanicLocation) == 4)
}

@Test func textTrimsAndSplitsByAsciiWhitespaceAndFindsBoundaries() throws {
    #expect(try taken(Str(" a  b\tc ").splitAsciiWhitespace()) == [Str("a"), Str("b"), Str("c")])
    #expect(Str("  x  ").trimAscii() == Str("x"))
    #expect(Str("  x  ").trimAsciiStart() == Str("x  "))
    #expect(Str("  x  ").trimAsciiEnd() == Str("  x"))
    let word = Str("héllo")
    #expect(word.floorCharBoundary(2) == 1 && word.ceilCharBoundary(2) == 3)
    #expect(word.floorCharBoundary(10) == 6 && word.ceilCharBoundary(10) == 6)
    #expect(try taken(Char.escapeDebug("\n")) == ["\\", "n"])
}

@Test(.stdLocations) func aSliceCopiesWithinItselfOverWhatItCopiesFromOrNot() throws {
    let vector = Vec(elements: [Int32(1), 2, 3, 4, 5])
    let slice = MutSlice(vector: vector)
    try slice.copyWithin(RustRange<Swift.UInt>(1, 4), 0, at: testPanicLocation)
    #expect(vector.elements == [2, 3, 4, 4, 5])
    try slice.copyWithin(RustRangeTo<Swift.UInt>(2), 3, at: testPanicLocation)
    #expect(vector.elements == [2, 3, 4, 2, 3])
    try slice.copyWithin(RustRangeInclusive<Swift.UInt>(0, 1), 2, at: testPanicLocation)
    #expect(vector.elements == [2, 3, 2, 3, 3])
    try slice.window(1..<5).copyWithin(RustRangeFrom<Swift.UInt>(2, .checked), 0, at: testPanicLocation)
    #expect(vector.elements == [2, 3, 3, 3, 3])
}

@Test(.stdLocations) func aCopyWithinASliceChecksItsRangeThenWhereItCopiesTo() throws {
    let slice = MutSlice(vector: Vec(elements: [Int32(1), 2, 3]))
    let past = raised { () throws(Panic) in
        try slice.copyWithin(RustRange<Swift.UInt>(1, 5), 0, at: testPanicLocation)
    }
    #expect(past?.message == Array("range end index 5 out of range for slice of length 3".utf8))
    #expect(past?.location == testPanicLocation)
    let destination = raised { () throws(Panic) in
        try slice.copyWithin(RustRange<Swift.UInt>(1, 3), 2, at: testPanicLocation)
    }
    #expect(destination?.message == Array("dest is out of bounds".utf8))
    #expect(destination?.location == testPanicLocation)
}

@Test(.stdLocations) func aSliceCopiesFillsRotatesAndSplits() throws {
    let vector = Vec(elements: [Int32(0), 0, 0])
    let slice = MutSlice(vector: vector)
    try slice.copyFromSlice([1, 2, 3], at: testPanicLocation)
    #expect(vector.elements == [1, 2, 3])
    #expect(throws: Panic.self) { try slice.copyFromSlice([1], at: testPanicLocation) }
    var made: Int32 = 0
    var dropped: [Int32] = []
    try slice.fillWith({ () throws(Panic) -> Int32 in
        made += 1
        return made * 10
    }, { (old: Int32) throws(Panic) in dropped.append(old) })
    #expect(vector.elements == [10, 20, 30] && dropped == [1, 2, 3])
    try slice.rotateRight(1)
    #expect(vector.elements == [30, 10, 20])
    #expect(throws: Panic.self) { try slice.rotateRight(4) }
    let split = Slices<Int32>.splitFirst([1, 2, 3])
    #expect(split?.0 == 1 && split.map { value in Swift.Array(value.1) } == [2, 3])
    #expect(Slices<Int32>.splitLast([])  == nil)
}

@Test(.stdLocations) func aCellSwapsWithAnotherAndPanicsSwappedWithItself() throws {
    let first = RefCell(Int32(1))
    let second = RefCell(Int32(2))
    try first.swap(second)
    #expect(first.value == 2 && second.value == 1)
    #expect(throws: Panic.self) { try first.swap(first) }
    #expect(first.borrows == 0)
}

@Test func aVectorAppendsAnotherLeavingItEmpty() throws {
    let left = Vec(elements: [Int32(1)])
    let right = Vec(elements: [Int32(2), 3])
    try left.append(right)
    #expect(left.elements == [1, 2, 3] && right.elements.isEmpty)
}

@Test func aCharEscapeWritesWhatIsLeftAndALiteralWhole() throws {
    let literal = Char.escapeDebug("a")
    _ = try literal.next()
    #expect(try displayed(literal, CharEscapeDebug.Display.self) == "a")
    #expect(try literal.sizeHint() == (0, 0))
    let escaped = Char.escapeDebug("\n")
    _ = try escaped.next()
    let copy = try CharEscapeDebug.Clone.clone(escaped, at: testPanicLocation)
    #expect(try displayed(escaped, CharEscapeDebug.Display.self) == "n")
    #expect(try copy.next() == "n" && escaped.front == 1)
}

@Test func aStringEscapeWritesWhatIsLeftWithoutSteppingIt() throws {
    let text = Str("a\nb").escapeDebug()
    #expect(try text.sizeHint() == (0, nil))
    _ = try text.next()
    _ = try text.next()
    #expect(try text.sizeHint() == (1, nil))
    #expect(try displayed(text, StrEscapeDebug.Display.self) == "nb")
    #expect(try taken(text) == ["n", "b"])
    #expect(try text.sizeHint() == (0, 0))
}
