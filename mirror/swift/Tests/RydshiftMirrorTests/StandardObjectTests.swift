import Testing

@testable import RydshiftMirror

/// What the `Display` of `Witness` writes of `value`.
func displayed<Witness: DisplayWitness>(_ value: Witness.Value, _ witness: Witness.Type) throws -> Swift.String {
    let sink = ByteSink()
    _ = try Witness.fmt(value, Formatter(sink))
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

/// A `dyn Error` that writes `name`, whose source is `cause`, and that notes its drop in `dropped`.
func failure(_ name: Swift.String, _ cause: DynError?, _ dropped: Box<[Swift.String]>) -> DynError {
    DynError(
        { (formatter: Formatter) throws(Panic) -> FmtResult in try formatter.writeStr(Str(bytes: Array(name.utf8)[...])) },
        { (formatter: Formatter) throws(Panic) -> FmtResult in try formatter.writeStr(Str(bytes: Array("Failure".utf8)[...])) },
        { () throws(Panic) -> DynError? in cause },
        { () throws(Panic) -> Void in dropped.value.append(name) }
    )
}

@Test(.stdLocations) func aDisplayObjectWritesAndDropsWhatItWasMadeOf() throws {
    let dropped = Box<[Swift.String]>([])
    let object = DynDisplay(
        { (formatter: Formatter) throws(Panic) -> FmtResult in try Integer<Int32>.Display.fmt(-7, formatter) },
        { () throws(Panic) -> Void in dropped.value.append("seven") }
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

@Test(.stdLocations) func anObjectOfAutoTraitsOnlyDropsWhatItWasMadeOf() throws {
    let dropped = Box<[Swift.String]>([])
    let object = DynAuto { () throws(Panic) -> Void in dropped.value.append("kept") }
    #expect(dropped.value.isEmpty)
    try object.drop()
    #expect(dropped.value == ["kept"])
}
