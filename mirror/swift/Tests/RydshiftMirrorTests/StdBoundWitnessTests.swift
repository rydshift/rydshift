import Testing

@testable import RydshiftMirror

/// What a bound holds, as Rust's `Debug` names it.
private func described(_ bound: Bound<UInt8>) -> Swift.String {
    switch bound {
    case .Included(let value): return "Included(\(value))"
    case .Excluded(let value): return "Excluded(\(value))"
    case .Unbounded: return "Unbounded"
    }
}

/// `range.start_bound()` and `range.end_bound()` as generic code over `R: RangeBounds<u8>` asks
/// them.
private func ends<Witness: RangeBoundsWitness>(_ range: Witness.Value, _ witness: Witness.Type)
    throws(Panic) -> [Swift.String] where Witness.Bounded == UInt8
{
    let start = try Witness.startBound(range)
    let end = try Witness.endBound(range)
    return [described(start), described(end)]
}

/// `range.contains(&item)` as generic code over `R: RangeBounds<u8>` asks it.
private func holds<Witness: RangeBoundsWitness>(_ range: Witness.Value, _ item: UInt8, _ witness: Witness.Type)
    throws(Panic) -> Swift.Bool where Witness.Bounded == UInt8
{
    try Witness.contains(
        range, item, Ordered<UInt8>.self, Primitive<UInt8>.self, Ordered<UInt8>.self,
        Primitive<UInt8>.self)
}

private enum IntListDefault: DefaultWitness {
    static func `default`() throws(Panic) -> [Int32] { [] }
}

private enum IntListExtend: ExtendWitness {
    typealias Value = [Int32]
    typealias Item = Int32

    static func extend<Iterable, Witness: IntoIteratorWitness>(
        _ value: MutRef<[Int32]>, _ iterable: Iterable, _ witness: Witness.Type, at location: Location
    ) throws(Panic) where Witness.Value == Iterable, Witness.Item == Int32 {
        let items = try madeIterator(iterable, witness)
        while let item = try items.next() { value.value.append(item) }
    }
}

private enum CharListDefault: DefaultWitness {
    static func `default`() throws(Panic) -> [Unicode.Scalar] { [] }
}

private enum CharListExtend: ExtendWitness {
    typealias Value = [Unicode.Scalar]
    typealias Item = Unicode.Scalar

    static func extend<Iterable, Witness: IntoIteratorWitness>(
        _ value: MutRef<[Unicode.Scalar]>, _ iterable: Iterable, _ witness: Witness.Type, at location: Location
    ) throws(Panic) where Witness.Value == Iterable, Witness.Item == Unicode.Scalar {
        let items = try madeIterator(iterable, witness)
        while let item = try items.next() { value.value.append(item) }
    }
}

@Test(.stdLocations) func aFallibleConversionIsTheImplOfItsTypes() throws {
    #expect(try IntegerTryFrom<Int64, UInt8>.tryFrom(200).okValue == 200)
    #expect(try IntegerTryFrom<Int64, UInt8>.tryFrom(300).errValue == TryFromIntError(.posOverflow))
    #expect(try IntegerTryFrom<Int64, Int16>.tryFrom(-5).okValue == -5)
    #expect(try TryIntoByTryFrom<IntegerTryFrom<Int32, UInt8>>.tryInto(-1).errValue == TryFromIntError(.negOverflow))
    #expect(try TryFromByInto<IntoByFrom<IntegerFrom<UInt8, UInt32>>>.tryFrom(7).okValue == 7)
    #expect(try CharTryFrom.tryFrom(0x41).okValue == "A")
    #expect(!(try CharTryFrom.tryFrom(0xD800).isOk))
}

@Test(.stdLocations) func anOwnedValueIsMadeOfABorrow() throws {
    #expect(try Displayed<Integer<Int32>.Display>.toString(-12).str == Str("-12"))
    let owned = try Str.ToOwned.toOwned(Str("text"), nil)
    #expect(owned.str == Str("text"))
    #expect(try Str.ToOwned.borrow(owned) == Str("text"))
}

@Test(.stdLocations) func aPlaceIsLentByItsPosition() throws {
    let values = Vec(elements: [Int32(1), 2, 3])
    var held = values
    let place = MutRef(get: { held }, set: { (written: Vec<Int32>) in held = written })
    try Vec<Int32>.IndexMutPosition.indexMut(place, 1, at: testPanicLocation).value = 0
    #expect(values.elements == [1, 0, 3])
    #expect(try Vec<Int32>.IndexPosition.index(values, 2, at: testPanicLocation) == 3)
    do {
        _ = try Vec<Int32>.IndexMutPosition.indexMut(place, 3, at: testPanicLocation)
        Issue.record("an index past the end did not panic")
    } catch let panic {
        #expect(Swift.String(decoding: panic.message, as: UTF8.self) == "index out of bounds: the len is 3 but the index is 3")
    }
    #expect(try Array(Vec<Int32>.AsMutSlice.derefMut(place).shared) == [1, 0, 3])

    let nested = Vec(elements: [Vec(elements: [Int32(4)])])
    var heldNested = nested
    let nestedPlace = MutRef(
        get: { heldNested }, set: { (written: Vec<Vec<Int32>>) in heldNested = written })
    try Vec<Vec<Int32>>.IndexMutObject.indexMut(
        nestedPlace, 0, at: testPanicLocation
    ).elements.append(5)
    #expect(nested.elements[0].elements == [4, 5])
}

@Test func aBoxLendsItsContentsMutably() throws {
    let number = Box(Int32(4))
    var heldNumber = number
    let numberPlace = MutRef(
        get: { heldNumber }, set: { (written: Box<Int32>) in heldNumber = written })
    try Box<Int32>.ContentsMut.derefMut(numberPlace).value = 5
    #expect(number.value == 5)

    let values = Box(Vec(elements: [Int32(1)]))
    var heldValues = values
    let valuesPlace = MutRef(
        get: { heldValues }, set: { (written: Box<Vec<Int32>>) in heldValues = written })
    try Box<Vec<Int32>>.ContentsMutHeld.derefMut(valuesPlace).elements.append(2)
    #expect(values.value.elements == [1, 2])
}

@Test(.stdLocations) func aRangeGivesItsEnds() throws {
    #expect(try ends(RustRange<UInt8>(1, 4), RustRange<UInt8>.RangeBounds.self) == ["Included(1)", "Excluded(4)"])
    #expect(try ends(RustRangeInclusive<UInt8>(2, 2), RustRangeInclusive<UInt8>.RangeBounds.self) == ["Included(2)", "Included(2)"])
    #expect(try ends(RustRangeFrom<UInt8>(3, .checked), RustRangeFrom<UInt8>.RangeBounds.self) == ["Included(3)", "Unbounded"])
    #expect(try ends((.Excluded(1), .Unbounded), PairRangeBounds<UInt8>.self) == ["Excluded(1)", "Unbounded"])
    let pair: (Bound<UInt8>, Bound<UInt8>) = (.Excluded(1), .Included(4))
    #expect(!(try holds(pair, 1, PairRangeBounds<UInt8>.self)))
    #expect(try holds(pair, 4, PairRangeBounds<UInt8>.self))
    #expect(!(try holds((.Unbounded, .Excluded(3)), 3, PairRangeBounds<UInt8>.self)))
    #expect(try holds(RustRangeInclusive<UInt8>(2, 2), 2, RustRangeInclusive<UInt8>.RangeBounds.self))
}

@Test(.stdLocations) func genericGatheringsUseDefaultAndExtendWitnesses() throws {
    let partitioned = try Elements([Int32(1), 2, 3, 4], .sequential).partitionInto(
        { (value: Int32) throws(Panic) in value.isMultiple(of: 2) },
        IntListDefault.self, IntListExtend.self, nil)
    #expect(partitioned.0 == [2, 4])
    #expect(partitioned.1 == [1, 3])

    let unzipped = try Elements([(Int32(1), Unicode.Scalar("a")), (2, Unicode.Scalar("b"))], .sequential)
        .unzipInto(
            IntListDefault.self, IntListExtend.self,
            CharListDefault.self, CharListExtend.self,
            nil, nil, nil, nil)
    #expect(unzipped.0 == [1, 2])
    #expect(unzipped.1 == [Unicode.Scalar("a"), Unicode.Scalar("b")])
}

@Test(.stdLocations) func anIteratorABoundSaysTheLengthOfIsAskedIt() throws {
    let items = Elements([Int32(1), 2, 3], .sequential)
    #expect(try ExactIteratingAs<Int32, Elements<Int32>>.len(items) == 3)
    let stepped = SteppedExact<ExactIteratingAs<Int32, Elements<Int32>>>(Elements([Int32(4), 5], .sequential))
    #expect(try stepped.len() == 2)
    #expect(try stepped.next() == 4)
    #expect(try stepped.len() == 1)
}

@Test(.stdLocations) func borrowedAndOwnedIteratorsKeepTheirCombinedCapabilities() throws {
    typealias Back = BackIteratingAs<Int32, Iter<Int32>>
    typealias Exact = ExactIteratingAs<Int32, Iter<Int32>>

    let owned = SteppedBackExact<Back, Exact>(
        Elements([Int32(1), 2, 3], .sequential),
        { (_: Iter<Int32>) throws(Panic) in })
    #expect(try owned.len() == 3)
    #expect(try owned.nextBack() == 3)
    #expect(try owned.len() == 2)

    var source: Iter<Int32> = Elements([Int32(4), 5, 6], .sequential)
    let place = MutRef(get: { source }, set: { (written: Iter<Int32>) in source = written })
    let combined = BorrowedBackExact<Back, Exact>(place)
    #expect(try combined.len() == 3)
    #expect(try combined.nextBack() == 6)
    #expect(try combined.next() == 4)

    var backSource: Iter<Int32> = Elements([Int32(7), 8], .sequential)
    let backPlace = MutRef(
        get: { backSource }, set: { (written: Iter<Int32>) in backSource = written })
    #expect(try BorrowedBack<Back>(backPlace).nextBack() == 8)

    var exactSource: Iter<Int32> = Elements([Int32(9), 10], .sequential)
    let exactPlace = MutRef(
        get: { exactSource }, set: { (written: Iter<Int32>) in exactSource = written })
    #expect(try BorrowedExact<Exact>(exactPlace).len() == 2)
}

@Test(.stdLocations) func aVectorTakesInWhatAnIterableGives() throws {
    let values = Vec(elements: [Int32(0)])
    var held = values
    let place = MutRef(get: { held }, set: { (written: Vec<Int32>) in held = written })
    try Vec<Int32>.Extend.extend(place, [Int32(1), 2], Arrays<Int32>.IntoIterator.self, at: gatheringCall)
    #expect(values.elements == [0, 1, 2])
}

@Test(.stdLocations) func aTypeIsToldApartByItsIdentity() throws {
    let byte = TypeId(low: 0x0123_4567_89ab_cdef, high: 0x0000_0000_0000_00ff)
    let wide = TypeId(low: 0x0123_4567_89ab_cdee, high: 0xffff_0000_0000_0000)
    #expect(byte == TypeId(low: 0x0123_4567_89ab_cdef, high: 0xff))
    #expect(byte != wide)
    // Rust's derive orders the low word first, whatever the high words are.
    #expect(try TypeId.Ord.cmp(wide, byte) == .Less)
    #expect(try debugged(byte, TypeId.Debug.self) == "TypeId(0x00000000000000ff0123456789abcdef)")
}

@Test(.stdLocations) func anErrorIsWrittenThroughItsSupertraits() throws {
    typealias Failing = Sourceless<TryFromIntError.Debug, TryFromIntError.Display>
    let error = TryFromIntError(.posOverflow)
    #expect(try RustString.displayed(error, Failing.Bound1.self).str == Str("number too large to fit in target type"))
    #expect(try Failing.source(error) == nil)
    let text = DynError.text(RustString(Str("broken")))
    #expect(try RustString.displayed(text, DynError.Error.Bound1.self).str == Str("broken"))
    #expect(try DynError.Error.source(text) == nil)
}
