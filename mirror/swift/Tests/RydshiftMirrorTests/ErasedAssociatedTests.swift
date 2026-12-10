import Testing

@testable import RydshiftMirror

// The erased witnesses of a value of an associated type generic over parameters of its own, held
// as `Any`: each forwards to the impl's witness its `erased` gives, the value read back as the
// impl's type.

private struct Span: Equatable {
    var start: Int32
    var length: UInt8
}

nonisolated(unsafe) private var spanDrops = 0

private enum SpanGlue: DropGlue {
    static func drop(_ value: Span) throws(Panic) { spanDrops += 1 }
}

private enum SpanClone: CloneWitness {
    typealias Value = Span
    static func clone(_ value: Span, at location: Location) throws(Panic) -> Span {
        Span(start: value.start, length: value.length &+ 1)
    }
}

private enum SpanEq: PartialEqWitness {
    typealias Value = Span
    typealias Other = Span
    static var isEq: Swift.Bool { true }
    static func eq(_ value: Span, _ other: Span, at location: Location) throws(Panic) -> Swift.Bool {
        value.start == other.start
    }
}

private enum SpanCompared: PartialOrdWitness {
    typealias Value = Span
    typealias Other = Span
    static func partialCmp(_ value: Span, _ other: Span, at location: Location) throws(Panic) -> Ordering? {
        Ordering.of(value.start, other.start)
    }
}

private enum SpanOrd: OrdWitness {
    typealias Value = Span
    typealias Comparing = SpanCompared
    static func cmp(_ value: Span, _ other: Span) throws(Panic) -> Ordering {
        Ordering.of(value.start, other.start)
    }
    static func maxDropping<Glue: DropGlue>(
        _ value: Span, _ other: Span, _ dropValue: Glue.Type
    ) throws(Panic) -> Span where Glue.Value == Span {
        let chosen = value.start < other.start ? other : value
        try dropValue.drop(value.start < other.start ? value : other)
        return chosen
    }
    static func minDropping<Glue: DropGlue>(
        _ value: Span, _ other: Span, _ dropValue: Glue.Type
    ) throws(Panic) -> Span where Glue.Value == Span { value }
    static func clampDropping<Glue: DropGlue>(
        _ value: Span, _ low: Span, _ high: Span, _ dropValue: Glue.Type, at location: Location
    ) throws(Panic) -> Span where Glue.Value == Span { value }
}

private enum SpanDefault: DefaultWitness {
    typealias Value = Span
    static func `default`() throws(Panic) -> Span { Span(start: 7, length: 0) }
}

private enum SpanAdd: AddWitness {
    typealias Value = Span
    typealias Rhs = UInt8
    typealias Output = Span
    static func add(_ value: Span, _ rhs: UInt8, at location: Location) throws(Panic) -> Span {
        Span(start: value.start, length: value.length &+ rhs)
    }
    static func _dropOutput(_ output: Span) throws(Panic) { spanDrops += 1 }
}

private enum SpanAddAssign: AddAssignWitness {
    typealias Value = Span
    typealias Rhs = UInt8
    static func addAssign(_ target: MutRef<Span>, _ rhs: UInt8, at location: Location) throws(Panic) {
        target.value.length &+= rhs
    }
}

private enum SpanFrom: FromWitness {
    typealias Value = Span
    typealias Source = Int32
    static func from(_ value: Int32) throws(Panic) -> Span { Span(start: value, length: 1) }
}

private enum SpanTryFrom: TryFromWitness {
    typealias Value = Span
    typealias Source = Int32
    typealias Error = Int32
    static func tryFrom(_ value: Int32) throws(Panic) -> RustResult<Span, Int32> {
        value < 0 ? .err(value) : .ok(Span(start: value, length: 0))
    }
    static func _dropError(_ error: Int32) throws(Panic) {}
}

private enum SpanHash: HashWitness {
    typealias Value = Span
    static func hash<State, Hashing: HasherWitness>(
        _ value: Span, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try Integer<Int32>.Hash.hash(value.start, state, hashing)
    }
}

private enum SpanOctal: OctalWitness {
    typealias Value = Span
    static func fmt(_ value: Span, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.writeStr(value.start == 2 ? Str("octal two") : Str("octal"))
    }
}

/// The erased witnesses of each bound, whose impl is the span's.
private enum ErasedSpanGlue: ErasedGlue {
    static var erased: any DropGlue.Type { SpanGlue.self }
}

private enum ErasedSpanClone: ErasedClone {
    typealias Value = Any
    static var erased: any CloneWitness.Type { SpanClone.self }
}

private enum ErasedSpanEq: ErasedPartialEq {
    typealias Value = Any
    typealias Other = Any
    static var erased: any PartialEqWitness.Type { SpanEq.self }
}

private enum ErasedSpanOrd: ErasedOrd {
    typealias Value = Any
    typealias Comparing = ErasedOrdComparing<Self>
    static var erased: any OrdWitness.Type { SpanOrd.self }
}

private enum ErasedSpanDefault: ErasedDefault {
    typealias Value = Any
    static var erased: any DefaultWitness.Type { SpanDefault.self }
}

/// An erased witness whose associated types the bound fixes: what it adds is a byte.
private enum ErasedSpanAdd: ErasedAdd {
    typealias Value = Any
    typealias Rhs = UInt8
    typealias Output = Any
    static var erased: any AddWitness.Type { SpanAdd.self }
}

private enum ErasedSpanAddAssign: ErasedAddAssign {
    typealias Value = Any
    typealias Rhs = UInt8
    static var erased: any AddAssignWitness.Type { SpanAddAssign.self }
}

private enum ErasedSpanFrom: ErasedFrom {
    typealias Value = Any
    typealias Source = Int32
    static var erased: any FromWitness.Type { SpanFrom.self }
}

private enum ErasedSpanTryFrom: ErasedTryFrom {
    typealias Value = Any
    typealias Source = Int32
    typealias Error = Int32
    static var erased: any TryFromWitness.Type { SpanTryFrom.self }
}

private enum ErasedSpanHash: ErasedHash {
    typealias Value = Any
    static var erased: any HashWitness.Type { SpanHash.self }
}

private enum ErasedSpanOctal: ErasedOctal {
    typealias Value = Any
    static var erased: any OctalWitness.Type { SpanOctal.self }
}

private var short: Any { Span(start: 2, length: 3) }
private var long: Any { Span(start: 5, length: 1) }

@Test func anErasedGlueDropsByTheImplsGlue() throws {
    let before = spanDrops
    try ErasedSpanGlue.drop(short)
    #expect(spanDrops == before + 1)
}

@Test func anErasedCloneClonesByTheImplsAndWritesTheTargetBack() throws {
    #expect(try ErasedSpanClone.clone(short, at: testPanicLocation) as? Span == Span(start: 2, length: 4))
    var target: Any = long
    try ErasedSpanClone.cloneFrom(&target, short, at: testPanicLocation)
    #expect(target as? Span == Span(start: 2, length: 4))
    var place: Any = long
    let lent = MutRef(get: { place }, set: { (written: Any) in place = written })
    try ErasedSpanClone.cloneFrom(lent, short, at: testPanicLocation)
    #expect(place as? Span == Span(start: 2, length: 4))
}

@Test(.stdLocations) func anErasedComparisonComparesByTheImpls() throws {
    #expect(try ErasedSpanEq.eq(short, Span(start: 2, length: 9), at: testPanicLocation))
    #expect(try ErasedSpanEq.ne(short, long))
    #expect(ErasedSpanEq.isEq)
    #expect(try ErasedSpanOrd.cmp(short, long) == .Less)
    #expect(try ErasedSpanOrd.Comparing.lt(short, long, at: testPanicLocation))
    #expect(try ErasedSpanOrd.Comparing.partialCmp(long, short, at: testPanicLocation) == .Greater)
}

@Test func anErasedOrdHandsTheImplsTheGlueOfItsOwnType() throws {
    let before = spanDrops
    let chosen = try ErasedSpanOrd.maxDropping(short, long, ErasedSpanGlue.self)
    #expect(chosen as? Span == Span(start: 5, length: 1))
    #expect(spanDrops == before + 1)
}

@Test func anErasedDefaultMakesTheImplsValue() throws {
    #expect(try ErasedSpanDefault.default() as? Span == Span(start: 7, length: 0))
}

@Test func anErasedOperatorTakesTheFixedRightSideAndDropsWhatItGives() throws {
    let sum = try ErasedSpanAdd.add(short, 4, at: testPanicLocation)
    #expect(sum as? Span == Span(start: 2, length: 7))
    let before = spanDrops
    try ErasedSpanAdd._dropOutput(sum)
    #expect(spanDrops == before + 1)
    var place: Any = short
    let lent = MutRef(get: { place }, set: { (written: Any) in place = written })
    try ErasedSpanAddAssign.addAssign(lent, 2, at: testPanicLocation)
    #expect(place as? Span == Span(start: 2, length: 5))
}

@Test func anErasedConversionMakesTheImplsValue() throws {
    #expect(try ErasedSpanFrom.from(9) as? Span == Span(start: 9, length: 1))
    #expect(try ErasedSpanFrom.from(9, at: testPanicLocation) as? Span == Span(start: 9, length: 1))
    guard case .ok(let made) = try ErasedSpanTryFrom.tryFrom(3) else {
        Issue.record("a conversion the impl makes")
        return
    }
    #expect(made as? Span == Span(start: 3, length: 0))
    guard case .err(let error) = try ErasedSpanTryFrom.tryFrom(-1) else {
        Issue.record("a conversion the impl refuses")
        return
    }
    #expect(error == -1)
}

@Test func anErasedHashWritesWhatTheImplsWrites() throws {
    var erased = DefaultHasher()
    try ErasedSpanHash.hash(short, MutRef(get: { erased }, set: { value in erased = value }), DefaultHasher.Hasher.self)
    var direct = DefaultHasher()
    try SpanHash.hash(Span(start: 2, length: 0), MutRef(get: { direct }, set: { value in direct = value }), DefaultHasher.Hasher.self)
    #expect(try DefaultHasher.Hasher.finish(erased) == DefaultHasher.Hasher.finish(direct))
}

@Test func anErasedFormatWritesWhatTheImplsWrites() throws {
    let output = RustString()
    _ = try ErasedSpanOctal.fmt(short, Formatter(output))
    #expect(output.str == Str("octal two"))
}

@Test func aRecastPlaceReadsAndWritesTheOriginal() throws {
    var place: Any = short
    let erased = MutRef(get: { place }, set: { (written: Any) in place = written })
    let viewed = erased.recast(Span.self)
    #expect(viewed.value == Span(start: 2, length: 3))
    viewed.value = Span(start: 8, length: 8)
    #expect(place as? Span == Span(start: 8, length: 8))
}
