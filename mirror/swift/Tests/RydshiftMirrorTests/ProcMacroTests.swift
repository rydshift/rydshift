import Testing

@testable import RydshiftMirror

/// Yields nothing, but says it will yield `lower` at least, and writes down where its hint was
/// asked and where it was stepped.
private final class Hinted<Item>: Iter<Item> {
    let lower: Swift.UInt
    var hinted: [Location] = []
    var visited: [Location] = []

    init(lower: Swift.UInt) {
        self.lower = lower
        super.init()
    }

    override func nextImpl() throws(Panic) -> Item? { nil }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (lower, nil) }

    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint {
        hinted.append(location)
        return (lower, nil)
    }

    override func forEachImpl(_ visitor: (Item) throws(Panic) -> Void, at location: Location) throws(Panic) {
        visited.append(location)
    }
}

@Test(.stdLocations) func anEmptyStreamIsWrittenAsRustsIs() throws {
    let stream = ProcMacro.newStream()
    #expect(ProcMacro.isEmpty(stream))
    #expect(try debugged(stream, TokenStream.Debug.self) == "TokenStream []")
    let written = try formatted { value in try TokenStream.Display.fmt(stream, value) }
    #expect(written == "")
    let padded = try formatted { (formatter: Formatter) in
        formatter.width = 4
        return try TokenStream.Display.fmt(stream, formatter)
    }
    #expect(padded == "")
    #expect(try TokenStream.Clone.clone(stream, at: testPanicLocation) == stream)
    #expect(try TokenStream.Default.default() == stream)
    #expect(try ProcMacro.intoIter(stream).count() == 0)
    #expect(!ProcMacro.isAvailable())
}

@Test(.stdLocations) func expandingAnEmptyStreamFails() throws {
    guard case .err(let error) = ProcMacro.expandExpr(ProcMacro.newStream()) else {
        Issue.record("`expand_expr` of an empty stream expanded")
        return
    }
    #expect(try debugged(error, ExpandError.Debug.self) == "ExpandError")
    let written = try formatted { value in try ExpandError.Display.fmt(error, value) }
    #expect(written == "macro expansion failed")
    let padded = try formatted { (formatter: Formatter) in
        formatter.width = 30
        return try ExpandError.Display.fmt(error, formatter)
    }
    #expect(padded == "macro expansion failed")
}

@Test(.stdLocations) func whatAsksTheBridgePanicsAsItsAbsenceMakesIt() {
    let outside = "procedural macro API is used outside of a procedural macro"
    #expect(panicked { () throws(Panic) in try ProcMacro.bridge(Str("a + b")) } == outside)
    #expect(panicked { () throws(Panic) in try TokenStream.FromStr.fromStr(Str("a")) } == outside)
    #expect(panicked { () throws(Panic) in try ProcMacro.punctNew("+", "Joint") } == outside)
    #expect(panicked { () throws(Panic) in try ProcMacro.f32Suffixed(1.5) } == outside)
}

@Test(.stdLocations) func punctuationAndFloatsAreCheckedBeforeTheBridge() {
    #expect(panicked { () throws(Panic) in try ProcMacro.punctNew("a", "Alone") } == "unsupported character `'a'`")
    #expect(panicked { () throws(Panic) in try ProcMacro.punctNew("\n", "Alone") } == "unsupported character `'\\n'`")
    #expect(panicked { () throws(Panic) in try ProcMacro.f64Suffixed(-.infinity) } == "Invalid float literal -inf")
    #expect(panicked { () throws(Panic) in try ProcMacro.f64Unsuffixed(.infinity) } == "Invalid float literal inf")
    #expect(panicked { () throws(Panic) in try ProcMacro.f32Unsuffixed(.nan) } == "Invalid float literal NaN")
}

@Test(.stdLocations) func gatheringAStreamAsksTheHintAtItsOwnSites() throws {
    let library = StdLocations.current.library
    let trees = Hinted<Never>(lower: 3)
    _ = try trees.collectTokenTrees()
    #expect(trees.hinted == [library.procMacroFromTreesSizeHint])
    #expect(trees.visited == [library.procMacroFromTreesForEach])
    let streams = Hinted<TokenStream>(lower: 2)
    var stream = TokenStream()
    let place = MutRef<TokenStream>(get: { stream }, set: { (written: TokenStream) in stream = written })
    try streams.extendStreams(into: place)
    #expect(streams.hinted == [library.procMacroExtendStreamsSizeHint])
    #expect(streams.visited == [library.procMacroExtendStreamsForEach])
}

@Test(.stdLocations) func aHintNoBufferHoldsIsACapacityOverflow() {
    var stream = TokenStream()
    let place = MutRef<TokenStream>(get: { stream }, set: { (written: TokenStream) in stream = written })
    // 20-byte trees fit no more than `isize::MAX` bytes; 4-byte handles fit four times as many.
    let trees = Hinted<Never>(lower: Swift.UInt(Swift.Int.max) / 20 + 1)
    #expect(panicked { () throws(Panic) in try trees.extendTrees(into: place) } == "capacity overflow")
    let fitting = Hinted<TokenStream>(lower: Swift.UInt(Swift.Int.max) / 20 + 1)
    #expect(panicked { () throws(Panic) in try fitting.collectTokenStreams() } == nil)
    let streams = Hinted<TokenStream>(lower: Swift.UInt(Swift.Int.max) / 4 + 1)
    #expect(panicked { () throws(Panic) in try streams.collectTokenStreams() } == "capacity overflow")
}
