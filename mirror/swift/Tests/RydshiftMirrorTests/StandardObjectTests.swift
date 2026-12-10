import Testing

@testable import RydshiftMirror

/// What the `Display` of `Witness` writes of `value`.
func displayed<Witness: DisplayWitness>(_ value: Witness.Value, _ witness: Witness.Type) throws -> Swift.String {
    let sink = ByteSink()
    _ = try Witness.fmt(value, Formatter(sink))
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

/// The identity the errors of these tests are told apart by.
let failureIdentity = TypeId(low: 0x5EED, high: 0xFA11)

/// A `dyn Error` that writes `name`, whose source is `cause`, that notes its drop in `dropped`,
/// and that was made of a place holding `name`, of the identity `failureIdentity`.
func failure(_ name: Swift.String, _ cause: DynError?, _ dropped: Box<[Swift.String]>) -> DynError {
    let place = Box(name)
    return DynError(
        { (formatter: Formatter) throws(Panic) -> FmtResult in try formatter.writeStr(Str(bytes: Array(name.utf8)[...])) },
        { (formatter: Formatter) throws(Panic) -> FmtResult in try formatter.writeStr(Str(bytes: Array("Failure".utf8)[...])) },
        { () throws(Panic) -> DynError? in cause },
        { () throws(Panic) -> Str in DynError.deprecatedDescription },
        { () throws(Panic) -> DynError? in cause },
        { () throws(Panic) -> Void in dropped.value.append(name) },
        RustLayout(size: 24, align: 8),
        DynError.Held(
            failureIdentity,
            place: MutRef(get: { place.value }, set: { (written: Swift.String) in place.value = written }))
    )
}

@Test(.stdLocations) func aDisplayObjectWritesAndDropsWhatItWasMadeOf() throws {
    let dropped = Box<[Swift.String]>([])
    let object = DynDisplay(
        { (formatter: Formatter) throws(Panic) -> FmtResult in try Integer<Int32>.Display.fmt(-7, formatter) },
        { () throws(Panic) -> Void in dropped.value.append("seven") },
        RustLayout(size: 4, align: 4)
    )
    #expect(try displayed(object, DynDisplay.Display.self) == "-7")
    #expect(dropped.value.isEmpty)
    try object.drop()
    #expect(dropped.value == ["seven"])
}

@Test(.stdLocations) func anErrorObjectWritesItsErrorBothWaysAndGivesItsSource() throws {
    let dropped = Box<[Swift.String]>([])
    let inner = failure("inner", nil, dropped)
    let outer = failure("outer", inner, dropped)
    #expect(try displayed(outer, DynError.Display.self) == "outer")
    #expect(try debugged(outer, DynError.Debug.self) == "Failure")
    let source = try #require(try outer.source())
    #expect(try displayed(source, DynError.Display.self) == "inner")
    #expect(try source.source() == nil)
    try outer.drop()
    #expect(dropped.value == ["outer"])
}

@Test(.stdLocations) func anErrorOfTextWritesTheTextAndQuotesItsDebug() throws {
    let error = DynError.text(RustString(Str("zero is \"not\" allowed")))
    #expect(try displayed(error, DynError.Display.self) == "zero is \"not\" allowed")
    #expect(try debugged(error, DynError.Debug.self) == "\"zero is \\\"not\\\" allowed\"")
    #expect(try error.source() == nil)
    try error.drop()
}

@Test(.stdLocations) func anErrorIsDowncastByTheIdentityOfWhatItWasMadeOf() throws {
    let error = failure("held", nil, Box<[Swift.String]>([]))
    let other = TypeId(low: 1, high: 2)
    #expect(error.holds(failureIdentity))
    #expect(!error.holds(other))
    #expect(error.downcastRef(failureIdentity, Swift.String.self) == "held")
    #expect(error.downcastRef(other, Swift.String.self) == nil)
    let lent = try #require(error.downcastMut(failureIdentity, Swift.String.self))
    lent.value = "changed"
    #expect(error.downcastRef(failureIdentity, Swift.String.self) == "changed")
    #expect(error.downcastMut(other, Swift.String.self) == nil)
}

@Test(.stdLocations) func anIoErrorLendsItsCustomErrorToBeChangedInPlace() throws {
    var io = IoError.other(Box(failure("held", nil, Box<[Swift.String]>([]))))
    let inner = try #require(IoError.getMut(MutRef(get: { io }, set: { value in io = value })))
    let lent = try #require(inner.value.downcastMut(failureIdentity, Swift.String.self))
    lent.value = "changed"
    #expect(IoError.getRef(io)?.downcastRef(failureIdentity, Swift.String.self) == "changed")
    var plain = IoError.unknownThreadCount
    #expect(IoError.getMut(MutRef(get: { plain }, set: { value in plain = value })) == nil)
}

@Test(.stdLocations) func aBoxedErrorIsDowncastIntoABoxOfItsValueOrGivenBack() throws {
    let boxed = Box(failure("boxed", nil, Box<[Swift.String]>([])))
    guard case .err(let back) = boxed.downcast(TypeId(low: 1, high: 2), Swift.String.self) else {
        Issue.record("a box of another type was downcast")
        return
    }
    #expect(back === boxed)
    guard case .ok(let moved) = boxed.downcast(failureIdentity, Swift.String.self) else {
        Issue.record("a box of the type was not downcast")
        return
    }
    #expect(moved.value == "boxed")
}

@Test(.stdLocations) func anErrorOfTextIsOfNoTypeAProgramNames() throws {
    let error = DynError.text(RustString(Str("text")))
    #expect(!error.holds(TypeId.string))
    #expect(error.downcastRef(TypeId.string, RustString.self) == nil)
}

@Test(.stdLocations) func anObjectOfAutoTraitsOnlyDropsWhatItWasMadeOf() throws {
    let dropped = Box<[Swift.String]>([])
    let object = DynAuto({ () throws(Panic) -> Void in dropped.value.append("kept") }, RustLayout(size: 24, align: 8))
    #expect(dropped.value.isEmpty)
    try object.drop()
    #expect(dropped.value == ["kept"])
}

/// `size_of_val` of an object reads the layout of the value it was made of, where generic code
/// takes the object unsized, and of a sized type the type's; the standard library's error of text
/// is as large as the `String` it holds.
@Test func aValueOfAnUnsizedObjectTypeIsAsLargeAsWhatItWasMadeOf() {
    let object = DynAuto({ () throws(Panic) -> Void in }, RustLayout(size: 24, align: 8))
    #expect(RustLayout.ofValue(object, RustLayout(size: 0, align: 1)) == RustLayout(size: 24, align: 8))
    #expect(RustLayout.ofValue(object, RustLayout(size: 16, align: 8)) == RustLayout(size: 16, align: 8))
    #expect(RustLayout.ofValue(Swift.UInt8(3), RustLayout(size: 0, align: 1)) == RustLayout(size: 0, align: 1))
    let text = DynError.text(RustString(Str("text")))
    #expect(RustLayout.ofValue(text, RustLayout(size: 0, align: 1)) == RustLayout(size: 24, align: 8))
}

/// The object generic code bound by `SliceIndex<[u32]>` is handed, as the generated code names it:
/// by what it indexes, borrowed and lent.
func indexedBy<Indexing: SliceIndexWitness>(_ index: Indexing.Value, _ witness: Indexing.Type) -> Indexing.Value
where Indexing.Container == ArraySlice<Swift.UInt32>, Indexing.Lending == MutSlice<Swift.UInt32> {
    index
}

/// The object generic code bound by `Neg<Output = i32>` is handed.
func negatedBy<Negating: NegWitness>(_ value: Negating.Value, _ witness: Negating.Type) -> Negating.Value
where Negating.Output == Swift.Int32 {
    value
}

@Test(.stdLocations) func anObjectOfSliceIndexIsHandedAsItsOwnImplAndDropsWhatItWasMadeOf() throws {
    let dropped = Box<[Swift.String]>([])
    let object = DynAuto({ () throws(Panic) -> Void in dropped.value.append("range") }, RustLayout(size: 24, align: 8))
    let ranges = HoldingObject.SliceIndex<
        DynAuto, ArraySlice<Swift.UInt32>, MutSlice<Swift.UInt32>, ArraySlice<Swift.UInt32>, MutSlice<Swift.UInt32>
    >.self
    let position = HoldingObject.SliceIndex<
        DynAuto, ArraySlice<Swift.UInt32>, MutSlice<Swift.UInt32>, Swift.UInt32, MutRef<Swift.UInt32>
    >.self
    let handed = indexedBy(indexedBy(object, ranges), position)
    #expect(dropped.value.isEmpty)
    try handed.drop()
    #expect(dropped.value == ["range"])
}

/// An object of a trait of the crate's whose supertrait is an operator, as the object it holds.
struct Negatable {
    let base: Swift.Int32
}

@Test(.stdLocations) func anObjectWhoseTraitHasAnOperatorSupertraitIsHandedAsItself() throws {
    let object = Negatable(base: 5)
    #expect(negatedBy(object, HoldingObject.Neg<Negatable, Swift.Int32>.self).base == 5)
}
