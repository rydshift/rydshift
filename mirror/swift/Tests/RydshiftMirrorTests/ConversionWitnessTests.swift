import Testing

@testable import RydshiftMirror

nonisolated(unsafe) private var gatheredStateDrops = 0

private enum GatheredStateGlue: DropGlue {
    typealias Value = RandomState

    static func drop(_ value: RandomState) throws(Panic) { gatheredStateDrops += 1 }
}

private enum PanickingIntoIterator: IntoIteratorWitness {
    typealias Value = [UInt8]
    typealias Item = UInt8
    typealias IntoIter = Elements<UInt8>
    typealias IntoIterBound0 = IteratingAs<UInt8, Elements<UInt8>>

    static func intoIter(_ value: [UInt8]) throws(Panic) -> Elements<UInt8> {
        try Panics.raise("iterator failed", at: testPanicLocation)
    }

    static func _dropValue(_ iterable: [UInt8]) throws(Panic) {}
}

/// `U::from(value)` as generic code over `U: From<T>` makes it: by the witness it is handed.
func converted<Witness: FromWitness>(_ value: Witness.Source, _ witness: Witness.Type)
    throws(Panic) -> Witness.Value
{
    try Witness.from(value)
}

/// `T::from_str(text)` as generic code over `T: FromStr` parses it.
func parsedBy<Witness: FromStrWitness>(_ text: Str, _ witness: Witness.Type)
    throws(Panic) -> RustResult<Witness.Value, Witness.Err>
{
    try Witness.fromStr(text)
}

/// `for item in iterable` as generic code over `J: IntoIterator` steps it: each item the iterator
/// its `into_iter` makes gives, by that iterator's impl.
func iteratedItems<Witness: IntoIteratorWitness>(_ iterable: Witness.Value, _ witness: Witness.Type)
    throws(Panic) -> [Witness.Item]
{
    var iterator = try Witness.intoIter(iterable)
    let place = MutRef(get: { iterator }, set: { (written: Witness.IntoIter) in iterator = written })
    var items: [Witness.Item] = []
    while let item = try Witness.IntoIterBound0.next(place) { items.append(item) }
    return items
}

@Test(.stdLocations) func aConversionOfTheStandardLibrarysKeepsTheValue() throws {
    #expect(try converted(-5, IntegerFrom<Int32, Int64>.self) == -5)
    #expect(try converted(true, IntegerFromBool<UInt8>.self) == 1)
    #expect(try converted("é" as Unicode.Scalar, IntegerFromChar<UInt32>.self) == 0xE9)
    #expect(try converted(65, CharFromByte.self) == "A")
    #expect(try converted(200, FloatFromInteger<UInt8, Double>.self) == 200)
    #expect(try converted(Str("text"), StringOfText<ReadStr>.self).str == Str("text"))
    #expect(try Reflexive<Int32>.from(9) == 9)
    #expect(try IntoByFrom<IntegerFrom<UInt8, UInt32>>.into(7) == 7)
}

@Test(.stdLocations) func textParsesByTheWitnessOfItsType() throws {
    #expect(try parsedBy(Str("42"), Integer<Int32>.FromStr.self).okValue == 42)
    #expect(!(try parsedBy(Str("300"), Integer<UInt8>.FromStr.self).isOk))
    #expect(try parsedBy(Str("2.5"), Floating<Double>.FromStr.self).okValue == 2.5)
    #expect(try parsedBy(Str("true"), Boolean.FromStr.self).okValue)
    #expect(!(try parsedBy(Str("ab"), Char.FromStr.self).isOk))
    #expect(try parsedBy(Str("words"), RustString.FromStr.self).okValue.str == Str("words"))
}

@Test(.stdLocations) func aViewLendsWhatItsTypeIsViewedAs() throws {
    let text = RustString(Str("text"))
    #expect(try RustString.AsStr.asRef(text) == Str("text"))
    #expect(try Array(RustString.AsBytes.asRef(text)) == [116, 101, 120, 116])
    #expect(try Array(Str.AsBytes.asRef(Str("ab"))) == [97, 98])
    #expect(try Array(Vec<Int32>.AsSlice.borrow(Vec(elements: [1, 2]))) == [1, 2])
    #expect(try Box<Int32>.Contents.deref(Box(4)) == 4)
    #expect(try Itself<Int32>.borrow(9) == 9)
}

@Test(.stdLocations) func aMutableViewWritesThroughThePlaceItBorrows() throws {
    var held: [Int32] = [7, 8]
    let place = MutRef(get: { held }, set: { (written: [Int32]) in held = written })
    if let first = try Arrays<Int32>.AsMutSlice.asMut(place).firstMut() { first.value = 70 }
    #expect(held == [70, 8])
    let vector = Vec<Int32>(elements: [1])
    let lent = try LentHeld<Vec<Int32>>.borrowMut(MutRef(get: { vector }, set: { (_: Vec<Int32>) in }))
    lent.elements.append(2)
    #expect(vector.elements == [1, 2])
    var number: Int32 = 5
    let numberPlace = MutRef(get: { number }, set: { (written: Int32) in number = written })
    let borrowed = try LentPlace<Int32>.borrowMut(numberPlace)
    borrowed.value *= 2
    #expect(number == 10)
    let boxed = Box<Int32>(4)
    try Box<Int32>.Contents.asMut(boxed).value += 2
    let boxedPlace = MutRef(get: { boxed }, set: { (_: Box<Int32>) in })
    try Box<Int32>.Contents.asMut(boxedPlace).value += 3
    #expect(boxed.value == 9)

    try LentPlace<Int32>.asMut(numberPlace).value += 1
    #expect(number == 11)

    var elements: [Int32] = [3, 4]
    let elementsPlace = MutRef(
        get: { elements }, set: { (written: [Int32]) in elements = written })
    var slice = MutSlice(array: elementsPlace)
    let slicePlace = MutRef(
        get: { slice }, set: { (written: MutSlice<Int32>) in slice = written })
    try MutSlice<Int32>.GenericLent.asMut(slicePlace).value[0] = 30
    #expect(elements == [30, 4])
}

@Test(.stdLocations) func anIterableGivesItsItemsByTheIteratorItMakes() throws {
    #expect(try iteratedItems(Vec<Int32>(elements: [1, 2]), Vec<Int32>.IntoIteratorCopy.self) == [1, 2])
    #expect(try iteratedItems([3], Arrays<Int32>.IntoIterator.self) == [3])
    #expect(try iteratedItems(4, Option<Int32>.IntoIterator.self) == [4])
    #expect(try iteratedItems(nil, Option<Int32>.IntoIterator.self) == [])
    #expect(try iteratedItems(RustRange<Int32>(0, 3), Iterable<IteratingAs<Int32, RustRange<Int32>>>.self) == [0, 1, 2])
}

@Test(.stdLocations) func aCollectionIsMadeOfWhatAnIterableGives() throws {
    let made = try Vec<Int32>.FromIterator<TableItems.Missing>.fromIter(
        RustRange<Int32>(1, 4), Iterable<IteratingAs<Int32, RustRange<Int32>>>.self, at: gatheringCall)
    #expect(made.elements == [1, 2, 3])
    let broken = try Vec<UInt8>.FromOptions<TableItems.Missing>.fromIter([1, nil, 2], Arrays<UInt8?>.IntoIterator.self, at: gatheringCall)
    #expect(broken == nil)
    let text = try RustString.FromChars.fromIter(["a", "b"], Arrays<Unicode.Scalar>.IntoIterator.self, at: gatheringCall)
    #expect(text.str == Str("ab"))
}

@Test(.stdLocations) func aHashCollectionWitnessDropsItsStateIfMakingTheIteratorPanics() throws {
    typealias Gathering = HashSet<UInt8, RandomState>.FromIterator<
        Integer<UInt8>.Hash, Primitive<UInt8>, RandomState.Default,
        RandomState.BuildHasher, GatheredStateGlue, TableGroup.Wide,
        TableItems.Missing>
    gatheredStateDrops = 0
    #expect(panicMessage { () throws(Panic) in
        _ = try Gathering.fromIter([1], PanickingIntoIterator.self, at: gatheringCall)
    } == "iterator failed")
    #expect(gatheredStateDrops == 1)
}

@Test(.stdLocations) func aSumOrAProductChecksForOverflowAsItsOperatorDoes() throws {
    let numbers: Iter<Int32> = Elements<Int32>([1, 2, 3], .sequential)
    #expect(try IntegerSum<Integer<Int32>.Add>.sum(numbers, Iterating<Int32>.self, at: gatheringCall) == 6)
    #expect(panicMessage { () throws(Panic) in
        let wide: Iter<Int8> = Elements<Int8>([100, 100], .sequential)
        _ = try IntegerSum<Integer<Int8>.Add>.sum(wide, Iterating<Int8>.self, at: gatheringCall)
    } == "attempt to add with overflow")
    let wrapped: Iter<Int8> = Elements<Int8>([100, 100], .sequential)
    #expect(try IntegerSum<Integer<Int8>.WrappingAdd>.sum(wrapped, Iterating<Int8>.self, at: gatheringCall) == -56)
    let factors: Iter<Int32> = Elements<Int32>([2, 3, 4], .sequential)
    #expect(try NumberProduct<Integer<Int32>.Mul>.product(factors, Iterating<Int32>.self, at: gatheringCall) == 24)
    let none: Iter<Double> = Elements<Double>([], .sequential)
    let sum = try FloatSum<Floating<Double>.Add>.sum(none, Iterating<Double>.self, at: gatheringCall)
    #expect(sum == 0 && sum.sign == .minus)
}

@Test(.stdLocations) func aDoubleEndedIteratorABoundHandsInStepsFromEitherEnd() throws {
    let stepped = SteppedBack<BackIteratingAs<Int32, Iter<Int32>>>(
        Elements<Int32>([1, 2, 3], .sequential), { (_: Iter<Int32>) throws(Panic) in })
    #expect(try stepped.nextBack() == 3)
    #expect(try stepped.next() == 1)
    #expect(try stepped.nextBack() == 2)
    #expect(try stepped.next() == nil)
}

@Test(.stdLocations) func anIteratorAnAdapterOwnsIsDroppedWithWhatItHasLeft() throws {
    var left: [Swift.UInt] = []
    let owning = SteppedOwning<IteratingAs<Int32, RustRange<Int32>>>(
        RustRange<Int32>(0, 3), { (range: RustRange<Int32>) throws(Panic) in left.append(try range.count()) })
    #expect(try owning.next() == 0)
    try owning.drop()
    #expect(left == [2])
}

@Test(.stdLocations) func aBoxedErrorOfACowOfTextWritesWhatTheCowOwnsOrBorrows() throws {
    let borrowed = try converted(.Borrowed(Str("lent")), BoxErrorOfCowText.self)
    #expect(try displayed(borrowed.value, DynError.Display.self) == "lent")
    let owned = try converted(.Owned(RustString(Str("kept"))), BoxErrorOfCowText.self)
    #expect(try debugged(owned.value, DynError.Debug.self) == "\"kept\"")
    try borrowed.value.drop()
    try owned.value.drop()
}

nonisolated(unsafe) private var abandonedGatherings: [[Int32]] = []

/// Records each vector it drops.
private enum AbandonedGlue: DropGlue {
    typealias Value = Vec<Int32>

    static func drop(_ value: Vec<Int32>) throws(Panic) { abandonedGatherings.append(value.elements) }
}

@Test(.stdLocations) func aResultGatheredByItsHeldImplDropsWhatThatBuiltAtAnErr() throws {
    typealias Gathering = RustResult<Vec<Int32>, UInt8>.FromIterator<
        Vec<Int32>.FromIterator<TableItems.Missing>, AbandonedGlue
    >
    abandonedGatherings = []
    let stopped = try Gathering.fromIter(
        [.ok(1), .err(7), .ok(3)], Arrays<RustResult<Int32, UInt8>>.IntoIterator.self, at: gatheringCall)
    guard case .err(let failure) = stopped else {
        Issue.record("a gathering past an `Err` gave its collection")
        return
    }
    #expect(failure == 7)
    #expect(abandonedGatherings == [[1]])
    let whole = try Gathering.fromIter([.ok(1), .ok(2)], Arrays<RustResult<Int32, UInt8>>.IntoIterator.self, at: gatheringCall)
    guard case .ok(let made) = whole else {
        Issue.record("a gathering of every `Ok` gave an `Err`")
        return
    }
    #expect(made.elements == [1, 2])
    #expect(abandonedGatherings == [[1]])
}

@Test(.stdLocations) func anRcMadeOfABoxSharesWhatTheBoxHeld() throws {
    let shared = try converted(Box(Int32(9)), RcFromBox<Int32>.self)
    #expect(shared.value == 9)
}
