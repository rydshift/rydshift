import Testing

@testable import RydshiftMirror

/// What `body` writes to a formatter of no options.
func built(_ body: (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    let sink = ByteSink()
    _ = try body(Formatter(sink))
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

/// What `body` writes to a formatter as `{:#?}` sets it.
func prettyBuilt(_ body: (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        formatter.alternate = true
        return try body(formatter)
    }
}

func shown(_ value: Int32) -> DynDebug {
    DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in try Integer<Int32>.Debug.fmt(value, inner) }
}

@Test(.stdLocations) func aStructIsWrittenByItsBuilder() throws {
    let point = { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugStruct(Str("Point")).field(Str("x"), shown(1)).field(Str("y"), shown(-2)).finish()
    }
    #expect(try built(point) == "Point { x: 1, y: -2 }")
    #expect(try prettyBuilt(point) == "Point {\n    x: 1,\n    y: -2,\n}")
    let fields = { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugStructFieldsFinish(Str("Many"), [Str("a"), Str("b")], [shown(1), shown(2)])
    }
    #expect(try built(fields) == "Many { a: 1, b: 2 }")
    #expect(panicMessage { () throws(Panic) in
        _ = try Formatter(ByteSink()).debugStructFieldsFinish(Str("Many"), [Str("a")], [])
    } == "assertion `left == right` failed\n  left: 1\n right: 0")
}

@Test(.stdLocations) func aTupleEndsWhereItsFieldsDoOrBeforeThem() throws {
    let pair = { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugTuple(Str("Pair")).field(shown(1)).finishNonExhaustive()
    }
    #expect(try built(pair) == "Pair(1, ..)")
    #expect(try prettyBuilt(pair) == "Pair(\n    1,\n    ..\n)")
    #expect(try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugTuple(Str("Pair")).finishNonExhaustive()
    } == "Pair(..)")
}

@Test(.stdLocations) func listsSetsAndMapsAreWrittenFromTheirEntries() throws {
    let list = { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugList().entries(Elements<Int32>([1, 2], .coercible), Integer<Int32>.Debug.self).finish()
    }
    #expect(try built(list) == "[1, 2]")
    #expect(try prettyBuilt(list) == "[\n    1,\n    2,\n]")
    #expect(try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugList().entry(shown(3)).finishNonExhaustive()
    } == "[3, ..]")
    #expect(try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugSet().finishNonExhaustive()
    } == "{..}")
    let map = { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugMap()
            .entries(Elements<(Str, Int32)>([(Str("a"), 1)], .coercible), Str.Debug.self, Integer<Int32>.Debug.self)
            .finish()
    }
    #expect(try built(map) == "{\"a\": 1}")
    #expect(try prettyBuilt(map) == "{\n    \"a\": 1,\n}")
    #expect(try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        try formatter.debugMap().key(shown(1)).value(shown(2)).finishNonExhaustive()
    } == "{1: 2, ..}")
    #expect(panicMessage { () throws(Panic) in
        _ = try Formatter(ByteSink()).debugMap().key(shown(1)).finish()
    } == "attempted to finish a map with a partial entry")
}

@Test(.stdLocations) func aFormatterPadsTextAndDigitsItIsHanded() throws {
    #expect(try built { (formatter: Formatter) throws(Panic) -> FmtResult in
        formatter.width = 5
        return try formatter.pad(Str("ab"))
    } == "ab   ")
    #expect(try prettyBuilt { (formatter: Formatter) throws(Panic) -> FmtResult in
        formatter.width = 6
        formatter.zeroPad = true
        return try formatter.padIntegral(true, Str("0x"), Str("2a"))
    } == "0x002a")
    let formatter = Formatter(ByteSink())
    formatter.width = 3
    #expect(formatter.widthCount == 3)
    #expect(formatter.precisionCount == nil)
    #expect(plain(Arguments(text: Str("plain")).asStr()) == "plain")
    #expect(Arguments([placeholder(0)], [display(Int32(1))]).asStr() == nil)
}
