import Testing

@testable import RydshiftMirror

/// An error whose `source` panics, so a test sees it asked.
private struct Asked {}

private enum AskedDebug: DebugWitness {
    typealias Value = Asked

    static func fmt(_ value: Asked, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.pad(Array("Asked".utf8))
    }
}

private enum AskedDisplay: DisplayWitness {
    typealias Value = Asked

    static func fmt(_ value: Asked, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.pad(Array("asked".utf8))
    }
}

private enum AskedError: ErrorWitness {
    typealias Value = Asked
    typealias Bound0 = AskedDebug
    typealias Bound1 = AskedDisplay

    static func source(_ value: Asked) throws(Panic) -> DynError? {
        try Panics.raise("source asked", at: testPanicLocation)
    }
}

@Test(.stdLocations) func aPointersErrorAsksTheErrorItPointsTo() throws {
    #expect(panicked { () throws(Panic) in try Box<Asked>.Error<AskedError>.source(Box(Asked())) } == "source asked")
    #expect(panicked { () throws(Panic) in try Rc<Asked>.Error<AskedError>.source(Rc(Asked())) } == "source asked")
}
