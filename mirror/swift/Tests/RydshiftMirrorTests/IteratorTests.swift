import Testing

@testable import RydshiftMirror

/// What `iterator` gives, from the front.
func taken<Item>(_ iterator: Iter<Item>) throws -> [Item] {
    var items: [Item] = []
    while let item = try iterator.next() { items.append(item) }
    return items
}

/// The hint as a pair Swift compares.
func hinted<Item>(_ iterator: Iter<Item>) throws -> [Swift.UInt?] {
    let (lower, upper) = try iterator.sizeHint()
    return [lower, upper]
}

@Test func adaptersHintAsRustsDo() throws {
    let elements = Elements<Int32>([1, 2, 3, 4, 5])
    #expect(try hinted(elements.chain(Elements([6]))) == [6, 6])
    #expect(try hinted(Elements<Int32>([1, 2, 3]).filter { (_: Int32) throws(Panic) in true }) == [0, 3])
    #expect(try hinted(Elements<Int32>([1, 2, 3]).take(2)) == [2, 2])
    #expect(try hinted(Elements<Int32>([1, 2, 3]).skip(5)) == [0, 0])
    #expect(try hinted(try Elements<Int32>([1, 2, 3, 4, 5]).stepBy(2)) == [3, 3])
    #expect(try hinted(RustRange<Int32>(0, 10).zip(Elements<Int32>([1, 2]))) == [2, 2])
    #expect(try hinted(Chars(Str("héllo"))) == [2, 6])
    #expect(try hinted(RustRangeInclusive<UInt8>(0, 255)) == [256, 256])
    #expect(try hinted(RustRange<UInt64>(0, UInt64.max)) == [Swift.UInt(UInt64.max), Swift.UInt(UInt64.max)])
}

@Test func aFlattenOfArraysCountsWhatItsSourceHolds() throws {
    let arrays = Elements<[Int32]>([[1, 2], [3, 4], [5, 6]])
    let flattened = arrays.flatten({ (inner: [Int32]) throws(Panic) in Elements(inner) }, fixed: 2)
    #expect(try hinted(flattened) == [6, 6])
    _ = try flattened.next()
    #expect(try hinted(flattened) == [5, 5])
    #expect(try taken(flattened) == [2, 3, 4, 5, 6])
}

@Test func rangesStepAsRustsDo() throws {
    let range = RustRange<Int8>(-128, 127)
    #expect(try range.nth(200) == 72)
    #expect(range.start == 73)
    #expect(try range.nth(100) == nil)
    #expect(range.start == 127)
    let inclusive = RustRangeInclusive<UInt8>(250, 255)
    #expect(try inclusive.nth(5) == 255)
    #expect(try inclusive.next() == nil)
    #expect(inclusive.isEmpty)
    #expect(!inclusive.contains(255))
    #expect(try debugged(inclusive, RustRangeInclusive<UInt8>.Debug<Integer<UInt8>.Debug>.self) == "0..=255 (exhausted)")
    #expect(try taken(RustRangeInclusive<Int32>(3, 1)) == [])
    let drained = RustRangeInclusive<UInt8>(3, 5)
    #expect(try taken(drained) == [3, 4, 5])
    #expect(try debugged(drained, RustRangeInclusive<UInt8>.Debug<Integer<UInt8>.Debug>.self) == "6..=5")
    let signed = RustRangeInclusive<Int32>(-3, 4)
    #expect(try signed.nth(7) == 4)
    #expect(try debugged(signed, RustRangeInclusive<Int32>.Debug<Integer<Int32>.Debug>.self) == "5..=4")
    #expect(try taken(RustRange<Int32>(0, 5).rev()) == [4, 3, 2, 1, 0])
}

@Test func doubleEndedAdaptersAgreeWithRust() throws {
    // `zip` from the back drops what the longer side holds past the shorter's end.
    let zipped = Elements<Int32>([1, 2, 3, 4]).zip(Elements<Int32>([10, 20]))
    let last = try zipped.nextBack()
    #expect(last?.0 == 2 && last?.1 == 20)
    // `enumerate` from the back counts what is left.
    let enumerated = Elements<Int32>([7, 8, 9]).enumerate()
    let back = try enumerated.nextBack()
    #expect(back?.0 == 2 && back?.1 == 9)
    #expect(try taken(Elements<Int32>([1, 2, 3, 4, 5]).take(3).rev()) == [3, 2, 1])
    #expect(try taken(Elements<Int32>([1, 2, 3, 4, 5]).skip(2).rev()) == [5, 4, 3])
    #expect(try taken(try Elements<Int32>([1, 2, 3, 4, 5, 6]).stepBy(4).rev()) == [5, 1])
    #expect(try taken(Chars(Str("aé€😀")).rev()) == ["😀", "€", "é", "a"])
}

@Test func peekableKeepsWhatItSaw() throws {
    let peekable = Elements<Int32>([1, 2, 3]).peekable()
    #expect(try peekable.peek() == 1)
    #expect(try hinted(peekable) == [3, 3])
    #expect(try peekable.nextIf { (value: Int32) throws(Panic) in value > 1 } == nil)
    #expect(try peekable.nextIfEq(1, Primitive<Int32>.self) == 1)
    #expect(try peekable.nextBack() == 3)
    #expect(try taken(peekable) == [2])
    #expect(try peekable.peek() == nil)
    #expect(try hinted(peekable) == [0, 0])
}

@Test func takeWhileAsksAgainOnceItsSourceEnds() throws {
    var calls = 0
    let source = FromFn<Int32> { () throws(Panic) in
        calls += 1
        return calls == 2 ? nil : Int32(calls)
    }
    let taking = source.takeWhile { (_: Int32) throws(Panic) in true }
    #expect(try taking.next() == 1)
    #expect(try taking.next() == nil)
    #expect(try taking.next() == 3)
}

@Test func consumersFindAsRustsDo() throws {
    #expect(try Elements<Int32>([3, 1, 3]).max(Ordered<Int32>.self) == 3)
    let keyed = Elements<(Int32, Int32)>([(1, 0), (2, 1), (1, 2)])
    #expect(try keyed.maxByKey({ (pair: (Int32, Int32)) throws(Panic) in pair.0 }, Ordered<Int32>.self)?.1 == 1)
    let firstMinimum = Elements<(Int32, Int32)>([(1, 0), (2, 1), (1, 2)])
    #expect(try firstMinimum.minByKey({ (pair: (Int32, Int32)) throws(Panic) in pair.0 }, Ordered<Int32>.self)?.1 == 0)
    #expect(try Elements<Int32>([1, 2, 3]).rposition { (value: Int32) throws(Panic) in value < 3 } == 1)
    #expect(try Elements<Int32>([1, 2]).cmp(Elements<Int32>([1, 2, 0]), Ordered<Int32>.self) == .Less)
    #expect(try Elements<Int32>([1, 2]).eq(Elements<Int32>([1, 2]), Primitive<Int32>.self))
    let sums: Int32? = try Elements<Int32?>([1, nil, 3]).foldSome(0, Integer<Int32>.add)
    #expect(sums == nil)
    #expect(try Elements<Int32>([Int32.max, 1]).fold(0, Integer<Int32>.wrappingAdd) == Int32.min)
    #expect(try Elements<Double>([]).fold(Floating<Double>.sumIdentity, Floating<Double>.add).sign == .minus)
}

@Test func collectStopsWhereRustsDoes() throws {
    var pulled = 0
    let source = Elements<Int32?>([1, nil, 3]).inspect { (_: Int32?) throws(Panic) in pulled += 1 }
    #expect(try source.collectOptionVec() == nil)
    #expect(pulled == 2)
    let text = try Elements<Unicode.Scalar>(["h", "é"]).collectString()
    #expect(text.bytes == Array("hé".utf8))
}

@Test func stepByZeroPanics() throws {
    #expect(throws: Panic.self) { try Elements<Int32>([1]).stepBy(0) }
}

@Test func lenOfAnInexactHintPanicsAsRustsDefaultDoes() throws {
    let filtered = Elements<Int32>([1, 2]).filter { (_: Int32) throws(Panic) in true }
    do {
        _ = try filtered.len()
        Issue.record("an inexact hint gave a length")
    } catch let panic {
        #expect(Swift.String(decoding: panic.message, as: UTF8.self)
            == "assertion `left == right` failed\n  left: Some(2)\n right: Some(0)")
    }
}
