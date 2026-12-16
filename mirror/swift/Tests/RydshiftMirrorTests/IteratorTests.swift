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

@Test(.stdLocations) func adaptersHintAsRustsDo() throws {
    let elements = Elements<Int32>([1, 2, 3, 4, 5], .coercible)
    #expect(try hinted(elements.chain(Elements([6], .coercible))) == [6, 6])
    #expect(try hinted(Elements<Int32>([1, 2, 3], .coercible).filter { (_: Int32) throws(Panic) in true }) == [0, 3])
    #expect(try hinted(Elements<Int32>([1, 2, 3], .coercible).take(2)) == [2, 2])
    #expect(try hinted(Elements<Int32>([1, 2, 3], .coercible).skip(5)) == [0, 0])
    #expect(try hinted(try Elements<Int32>([1, 2, 3, 4, 5], .coercible).stepBy(2)) == [3, 3])
    #expect(try hinted(try RustRange<Int32>(0, 10).zip(Elements<Int32>([1, 2], .coercible))) == [2, 2])
    #expect(try hinted(Chars(Str("héllo"))) == [2, 6])
    #expect(try hinted(RustRangeInclusive<UInt8>(0, 255)) == [256, 256])
    #expect(try hinted(RustRange<UInt64>(0, UInt64.max)) == [Swift.UInt(UInt64.max), Swift.UInt(UInt64.max)])
}

@Test(.stdLocations) func aFlattenOfArraysCountsWhatItsSourceHolds() throws {
    let arrays = Elements<[Int32]>([[1, 2], [3, 4], [5, 6]], .coercible)
    let flattened = arrays.flatten({ (inner: [Int32]) throws(Panic) in Elements(inner, .positional) }, .fixed(2), keeps: false)
    #expect(try hinted(flattened) == [6, 6])
    _ = try flattened.next()
    #expect(try hinted(flattened) == [5, 5])
    #expect(try taken(flattened) == [2, 3, 4, 5, 6])
}

@Test(.stdLocations) func rangesStepAsRustsDo() throws {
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

@Test(.stdLocations) func doubleEndedAdaptersAgreeWithRust() throws {
    // `zip` from the back drops what the longer side holds past the shorter's end.
    let zipped = try Elements<Int32>([1, 2, 3, 4], .sequential).zip(Elements<Int32>([10, 20], .coercible))
    let last = try zipped.nextBack()
    #expect(last?.0 == 2 && last?.1 == 20)
    // `enumerate` from the back counts what is left.
    let enumerated = Elements<Int32>([7, 8, 9], .coercible).enumerate()
    let back = try enumerated.nextBack()
    #expect(back?.0 == 2 && back?.1 == 9)
    #expect(try taken(Elements<Int32>([1, 2, 3, 4, 5], .coercible).take(3).rev()) == [3, 2, 1])
    #expect(try taken(Elements<Int32>([1, 2, 3, 4, 5], .coercible).skip(2).rev()) == [5, 4, 3])
    #expect(try taken(try Elements<Int32>([1, 2, 3, 4, 5, 6], .coercible).stepBy(4).rev()) == [5, 1])
    #expect(try taken(Chars(Str("aé€😀")).rev()) == ["😀", "€", "é", "a"])
}

@Test(.stdLocations) func peekableKeepsWhatItSaw() throws {
    let peekable = Elements<Int32>([1, 2, 3], .coercible).peekable()
    #expect(try peekable.peek() == 1)
    #expect(try hinted(peekable) == [3, 3])
    #expect(try peekable.nextIf { (value: Int32) throws(Panic) in value > 1 } == nil)
    #expect(try peekable.nextIfEq(1, Primitive<Int32>.self) == 1)
    #expect(try peekable.nextBack() == 3)
    #expect(try taken(peekable) == [2])
    #expect(try peekable.peek() == nil)
    #expect(try hinted(peekable) == [0, 0])
}

@Test(.stdLocations) func takeWhileAsksAgainOnceItsSourceEnds() throws {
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

@Test(.stdLocations) func consumersFindAsRustsDo() throws {
    #expect(try Elements<Int32>([3, 1, 3], .coercible).max(Ordered<Int32>.self) == 3)
    let keyed = Elements<(Int32, Int32)>([(1, 0), (2, 1), (1, 2)], .coercible)
    #expect(try keyed.maxByKey({ (pair: (Int32, Int32)) throws(Panic) in pair.0 }, Ordered<Int32>.self)?.1 == 1)
    let firstMinimum = Elements<(Int32, Int32)>([(1, 0), (2, 1), (1, 2)], .coercible)
    #expect(try firstMinimum.minByKey({ (pair: (Int32, Int32)) throws(Panic) in pair.0 }, Ordered<Int32>.self)?.1 == 0)
    #expect(try Elements<Int32>([1, 2, 3], .coercible).rposition { (value: Int32) throws(Panic) in value < 3 } == 1)
    #expect(try Elements<Int32>([1, 2], .coercible).cmp(Elements<Int32>([1, 2, 0], .coercible), Ordered<Int32>.self) == .Less)
    #expect(try Elements<Int32>([1, 2], .coercible).eq(Elements<Int32>([1, 2], .coercible), Primitive<Int32>.self))
    let sums: Int32? = try Elements<Int32?>([1, nil, 3], .coercible).foldSome(0, Integer<Int32>.sumAdd)
    #expect(sums == nil)
    #expect(try Elements<Int32>([Int32.max, 1], .coercible).fold(0, Integer<Int32>.wrappingAdd) == Int32.min)
    #expect(try Elements<Double>([], .coercible).fold(Floating<Double>.sumIdentity, Floating<Double>.add).sign == .minus)
}

@Test(.stdLocations) func collectStopsWhereRustsDoes() throws {
    var pulled = 0
    let source = Elements<Int32?>([1, nil, 3], .coercible).inspect { (_: Int32?) throws(Panic) in pulled += 1 }
    #expect(try source.collectOptionVec() == nil)
    #expect(pulled == 2)
    let text = try Elements<Unicode.Scalar>(["h", "é"], .coercible).collectString()
    #expect(text.bytes == Array("hé".utf8))
}

@Test(.stdLocations) func stepByZeroPanics() throws {
    #expect(throws: Panic.self) { try Elements<Int32>([1], .coercible).stepBy(0) }
}

@Test(.stdLocations) func lenOfAnInexactHintPanicsAsRustsDefaultDoes() throws {
    let filtered = Elements<Int32>([1, 2], .coercible).filter { (_: Int32) throws(Panic) in true }
    do {
        _ = try filtered.len()
        Issue.record("an inexact hint gave a length")
    } catch let panic {
        #expect(Swift.String(decoding: panic.message, as: UTF8.self)
            == "assertion `left == right` failed\n  left: Some(2)\n right: Some(0)")
    }
}

/// A program's `Ord` whose comparisons are written down, as the fixture's `Key` logs them.
nonisolated(unsafe) var logged: [Swift.String] = []

enum KeyOrder: PartialOrdWitness {
    typealias Value = Int32
    typealias Other = Int32

    static func partialCmp(_ value: Int32, _ other: Int32, at location: Location) throws(Panic) -> Ordering? {
        logged.append("partial_cmp(\(value), \(other))")
        return Ordering.of(value, other)
    }

    static func lt(_ value: Int32, _ other: Int32, at location: Location) throws(Panic) -> Swift.Bool {
        logged.append("lt(\(value), \(other))")
        return value < other
    }
}

enum KeyTotal: OrdWitness {
    typealias Value = Int32
    typealias Comparing = KeyOrder

    static func cmp(_ value: Int32, _ other: Int32) throws(Panic) -> Ordering {
        logged.append("cmp(\(value), \(other))")
        return Ordering.of(value, other)
    }
}

@Test(.stdLocations) func maxAndClampCompareAsOrdsDefaultsDo() throws {
    logged = []
    #expect(try Elements<Int32>([1, 2], .positional).max(KeyTotal.self) == 2)
    #expect(logged == ["lt(2, 1)"])
    logged = []
    #expect(try Elements<Int32>([2, 1], .positional).min(KeyTotal.self) == 1)
    #expect(logged == ["lt(1, 2)"])
    logged = []
    #expect(try KeyTotal.clamp(5, 1, 3, at: testPanicLocation) == 3)
    #expect(logged == ["partial_cmp(1, 3)", "lt(5, 1)", "partial_cmp(5, 3)"])
}

@Test(.stdLocations) func zipReadsSidesByPositionAsRustsDoes() throws {
    var calls = 0
    let counting = { (value: Int32) throws(Panic) -> Int32 in
        calls += 1
        return value
    }
    let gathered = try Elements<Int32>([1, 2, 3], .coercible).map(counting).zip(Elements<Int32>([10], .coercible)).collectVec()
    #expect(gathered.elements.count == 1 && calls == 1)
    calls = 0
    let zipped = try Elements<Int32>([1, 2, 3], .coercible).map(counting).zip(Elements<Int32>([10, 20], .coercible))
    #expect(try zipped.next()?.0 == 1)
    #expect(try zipped.nextBack()?.0 == 2)
    #expect(try zipped.next() == nil)
    #expect(calls == 3)
}

@Test(.stdLocations) func eqOfTrustedLengthsComparesNoneThatDiffer() throws {
    var calls = 0
    let counting = { (value: Int32) throws(Panic) -> Int32 in
        calls += 1
        return value
    }
    let longer = Elements<Int32>([1, 2], .coercible).map(counting)
    #expect(try !longer.eq(Elements<Int32>([1], .coercible), Primitive<Int32>.self))
    #expect(calls == 0)
}

@Test(.stdLocations) func repeatClonesOnlyWhatItGives() throws {
    var clones = 0
    let cloning = { (value: Int32) throws(Panic) -> Int32 in
        clones += 1
        return value
    }
    _ = try Repeat<Int32>(1, cloning).nth(3)
    #expect(clones == 1)
    clones = 0
    _ = try Repeat<Int32>(1, cloning).take(5).count()
    #expect(clones == 0)
    clones = 0
    _ = try RepeatN<Int32>(1, 5, cloning).nth(2)
    #expect(clones == 1)
    #expect(try Repeat<Int32>(7, cloning).take(3).nextBack() == 7)
    #expect(try Repeat<Int32>(7, cloning).take(3).rposition { (value: Int32) throws(Panic) in value == 7 } == 2)
}

@Test(.stdLocations) func statesAfterSteppingAreRusts() throws {
    let options = Elements<Int32?>([1, nil, 2], .coercible)
    let flattened = options.flatten({ (item: Int32?) throws(Panic) in Elements(optional: item) }, .atMostOne(fixed: nil), keeps: false)
    #expect(try hinted(flattened) == [0, 3])
    let peekable = Elements<Int32>([1, 2], .positional).peekable()
    _ = try peekable.peek()
    #expect(try peekable.nextBack() == 2)
    #expect(try peekable.nextBack() == 1)
    #expect(try hinted(peekable) == [0, 0])
    #expect(try peekable.next() == nil)
    let inclusive = RustRangeInclusive<UInt8>(0, 3)
    #expect(try inclusive.find { (value: UInt8) throws(Panic) in value == 3 } == 3)
    #expect(try debugged(inclusive, RustRangeInclusive<UInt8>.Debug<Integer<UInt8>.Debug>.self) == "3..=3 (exhausted)")
    let chained = RustRange<Int32>(0, 3).chain(RustRange<Int32>(5, 8))
    #expect(try chained.nth(4) == 6)
    #expect(try chained.next() == 7)
    let skipped = RustRange<Int32>(0, 10).skip(3)
    #expect(try skipped.nthBack(2) == 7)
    #expect(try skipped.next() == 3)
    #expect(try RustRange<Int32>(0, 10).stepBy(3).nth(2) == 6)
}

@Test(.stdLocations) func aChainOfCopiesCollectedInPlaceIsReadByPosition() throws {
    var calls = 0
    let counting = { (value: Int32) throws(Panic) -> Int32 in
        calls += 1
        return value * 2
    }
    let growth = VecGrowth(size: 4, align: 4)
    let longer = Vec<Int32>(elements: [1, 2, 3], growth: growth, cap: 3)
    let shorter = Vec<Int32>(elements: [10], growth: growth, cap: 1)
    // Read by position, the map is called once for the one pair; stepped, it is called again
    // for the item past the shorter side.
    let paired = try longer.intoIter(.positional).map(counting).zip(shorter.intoIter(.positional))
        .map { (pair: (Int32, Int32)) throws(Panic) -> Int32 in pair.0 + pair.1 }
        .collectVec(VecGrowth(size: 4, align: 4))
    #expect(paired.elements == [12] && calls == 1)
    calls = 0
    let stepped = try Vec<Int32>(elements: [1, 2, 3], growth: growth, cap: 3).intoIter(.sequential).map(counting)
        .zip(Vec<Int32>(elements: [10], growth: growth, cap: 1).intoIter(.sequential))
        .map { (pair: (Int32, Int32)) throws(Panic) -> Int32 in pair.0 + pair.1 }
        .collectVec(VecGrowth(size: 4, align: 4))
    #expect(stepped.elements == [12] && calls == 2)
}
