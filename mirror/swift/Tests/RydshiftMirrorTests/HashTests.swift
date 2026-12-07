import Testing

@testable import RydshiftMirror

/// What `DefaultHasher` gives for `value` hashed by `witness`.
func sipped<Hashed: HashWitness>(_ value: Hashed.Value, _ witness: Hashed.Type) throws -> UInt64 {
    var hasher = DefaultHasher()
    let place = MutRef<DefaultHasher>(get: { hasher }, set: { (written: DefaultHasher) in hasher = written })
    try witness.hash(value, place, DefaultHasher.Hasher.self)
    return try DefaultHasher.Hasher.finish(hasher)
}

/// A hasher that writes down each call it is asked, keeping Rust's defaults but `write_u32`.
struct Recorder {
    var calls: [Swift.String] = []

    enum Hasher: HasherWitness {
        typealias Value = Recorder

        static func write(_ hasher: MutRef<Recorder>, _ bytes: ArraySlice<UInt8>) throws(Panic) {
            hasher.value.calls.append("\(Array(bytes))")
        }

        static func finish(_ hasher: Recorder) throws(Panic) -> UInt64 {
            UInt64(hasher.calls.count)
        }

        static func writeU32(_ hasher: MutRef<Recorder>, _ value: UInt32) throws(Panic) {
            hasher.value.calls.append("u32 \(value)")
        }
    }
}

/// The calls `value`'s `Hash` makes of a hasher.
func recorded<Hashed: HashWitness>(_ value: Hashed.Value, _ witness: Hashed.Type) throws -> [Swift.String] {
    var recorder = Recorder()
    let place = MutRef<Recorder>(get: { recorder }, set: { (written: Recorder) in recorder = written })
    try witness.hash(value, place, Recorder.Hasher.self)
    return recorder.calls
}

@Test(.stdLocations) func defaultHasherIsRustsSipHash() throws {
    #expect(try DefaultHasher.Hasher.finish(DefaultHasher()) == 15_130_871_412_783_076_140)
    #expect(try sipped(5, Integer<UInt32>.Hash.self) == 14_828_406_784_900_857_967)
    #expect(try sipped(-1, Integer<Int8>.Hash.self) == 3_476_900_567_878_811_119)
    #expect(try sipped(7, Integer<Swift.UInt>.Hash.self) == 7_364_705_619_221_056_123)
    #expect(try sipped(UInt128.max, Integer<UInt128>.Hash.self) == 3_819_785_013_809_161_115)
    #expect(try sipped(str("text"), Str.Hash.self) == 9_737_151_508_951_142_383)
    #expect(try sipped(RustString(str("text")), RustString.Hash.self) == 9_737_151_508_951_142_383)
    #expect(try sipped("x", Char.Hash.self) == 1_831_594_888_791_778_237)
    #expect(try sipped(true, Boolean.Hash.self) == 4_952_851_536_318_644_461)
    #expect(try sipped((), Unit.Hash.self) == 15_130_871_412_783_076_140)
    #expect(try sipped(Optional(5), Option<UInt8>.Hash<Integer<UInt8>.Hash>.self) == 177_042_301_552_483_903)
    #expect(try sipped(nil, Option<UInt8>.Hash<Integer<UInt8>.Hash>.self) == 13_646_096_770_106_105_413)
    typealias Triple = TupleHash<Integer<UInt8>.Hash, Integer<UInt16>.Hash, Char.Hash>
    #expect(try sipped((1, 2, "z"), Triple.self) == 8_681_784_150_063_202_700)
    #expect(
        try sipped(Tuple1(UInt32(5)), Tuple1<UInt32>.Hash<Integer<UInt32>.Hash>.self)
            == 14_828_406_784_900_857_967)
    #expect(try sipped([1, 2, 3][...], Slices<UInt16>.Hash<Integer<UInt16>.Hash>.self) == 16_153_954_428_721_306_693)
    #expect(try sipped(Vec(elements: [1, 2, 3]), Vec<UInt16>.Hash<Integer<UInt16>.Hash>.self) == 16_153_954_428_721_306_693)
    typealias Nested = Arrays<[UInt8]>.Hash<Arrays<UInt8>.Hash<Integer<UInt8>.Hash>>
    #expect(try sipped([[1, 2], [3, 4]], Nested.self) == 7_135_583_448_860_114_468)
    #expect(try sipped([str("a"), str("bc")][...], Slices<Str>.Hash<Str.Hash>.self) == 15_866_285_593_205_758_745)
    #expect(try sipped(Box(Int64(9)), Box<Int64>.Hash<Integer<Int64>.Hash>.self) == 13_091_357_170_910_775_568)
    typealias Outcome = RustResult<UInt8, Unicode.Scalar>.Hash<Integer<UInt8>.Hash, Char.Hash>
    #expect(try sipped(.ok(2), Outcome.self) == 16_546_596_690_377_609_769)
    #expect(try sipped(.err("e"), Outcome.self) == 6_734_202_283_541_158_257)
    #expect(try sipped(.Less, Ordering.Hash.self) == 3_476_900_567_878_811_119)
    #expect(try sipped(.Greater, Ordering.Hash.self) == 4_952_851_536_318_644_461)
    var long = DefaultHasher()
    long.taken(Array("0123456789abcdefghij".utf8)[...])
    #expect(long.finished == 14_095_073_027_765_101_786)
}

@Test func defaultHasherDebugShowsRustsNestedSipHashState() throws {
    #expect(
        try debugged(DefaultHasher(), DefaultHasher.Debug.self)
            == "DefaultHasher(SipHasher13 { hasher: Hasher { k0: 0, k1: 0, length: 0, state: State { v0: 8317987319222330741, v2: 7816392313619706465, v1: 7237128888997146477, v3: 8387220255154660723 }, tail: 0, ntail: 0, _marker: PhantomData<core::hash::sip::Sip13Rounds> } })")
}

@Test(.stdLocations) func aHasherIsAskedWhatRustsIs() throws {
    #expect(try recorded(3, Integer<UInt32>.Hash.self) == ["u32 3"])
    #expect(try recorded(-1, Integer<Int32>.Hash.self) == ["u32 4294967295"])
    #expect(try recorded("x", Char.Hash.self) == ["u32 120"])
    #expect(try recorded(2, Integer<UInt16>.Hash.self) == ["[2, 0]"])
    #expect(try recorded(str("hi"), Str.Hash.self) == ["[104, 105]", "[255]"])
    #expect(try recorded(Optional(5), Option<UInt8>.Hash<Integer<UInt8>.Hash>.self)
        == ["[1, 0, 0, 0, 0, 0, 0, 0]", "[5]"])
    #expect(try recorded([1, 2][...], Slices<UInt8>.Hash<Integer<UInt8>.Hash>.self)
        == ["[2, 0, 0, 0, 0, 0, 0, 0]", "[1, 2]"])
}

@Test(.stdLocations) func aBorrowedHasherIsTheHasherItBorrows() throws {
    var recorder = Recorder()
    let place = MutRef<Recorder>(get: { recorder }, set: { (written: Recorder) in recorder = written })
    var borrow = place
    let borrowed = MutRef<MutRef<Recorder>>(get: { borrow }, set: { (written: MutRef<Recorder>) in borrow = written })
    try MutRef<Recorder>.Hasher<Recorder.Hasher>.writeU32(borrowed, 4)
    try MutRef<Recorder>.Hasher<Recorder.Hasher>.writeU8(borrowed, 1)
    #expect(recorder.calls == ["u32 4", "[1]"])
    #expect(try MutRef<Recorder>.Hasher<Recorder.Hasher>.finish(place) == 2)
}

/// What SipHash-1-3 keyed with `k0` and `k1` gives for `value` hashed by `witness`.
func keyed<Hashed: HashWitness>(_ k0: UInt64, _ k1: UInt64, _ value: Hashed.Value, _ witness: Hashed.Type) throws
    -> UInt64
{
    var hasher = DefaultHasher(k0: k0, k1: k1)
    let place = MutRef<DefaultHasher>(get: { hasher }, set: { (written: DefaultHasher) in hasher = written })
    try witness.hash(value, place, DefaultHasher.Hasher.self)
    return try DefaultHasher.Hasher.finish(hasher)
}

@Test(.stdLocations) func aRandomStateHashesWithKeyedSipHashAndStepsItsKeys() throws {
    #expect(try keyed(1, 2, 5, Integer<UInt32>.Hash.self) == 1_826_292_973_277_708_239)
    #expect(try keyed(0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, str("text"), Str.Hash.self)
        == 2_674_786_965_731_485_589)
    #expect(try keyed(UInt64.max, 0, [1, 2, 3][...], Slices<UInt16>.Hash<Integer<UInt16>.Hash>.self)
        == 12_871_446_261_067_272_621)
    let first = RandomState()
    let second = RandomState()
    #expect(second.k0 == first.k0 &+ 1)
    #expect(second.k1 == first.k1)
    let cloned = try RandomState.Clone.clone(second, at: testPanicLocation)
    #expect(cloned.k0 == second.k0 && cloned.k1 == second.k1)
}

@Test func hashBuilderStatesHaveRustsDebugOutput() throws {
    #expect(try debugged(RandomState(), RandomState.Debug.self) == "RandomState { .. }")
    typealias State = BuildHasherDefault<DefaultHasher>
    #expect(try debugged(State(), State.Debug.self) == "BuildHasherDefault")
}

/// A state whose `BuildHasher` writes its own `hash_one`, which says it ran.
enum OwnHashOne: BuildHasherWitness {
    typealias Value = UInt8
    typealias Hashing = DefaultHasher.Hasher
    nonisolated(unsafe) static var ran = 0

    static func buildHasher(_ state: UInt8) throws(Panic) -> DefaultHasher { DefaultHasher(k0: 0, k1: 0) }

    static func hashOne<Hashed, HashedBy: HashWitness>(
        _ state: UInt8, _ value: Hashed, _ hashed: HashedBy.Type
    ) throws(Panic) -> UInt64 where HashedBy.Value == Hashed {
        ran += 1
        return 99
    }
}

/// `hash_one` through the witness alone, as generic code and a map ask it.
func hashedThrough<Building: BuildHasherWitness>(_ building: Building.Type, _ state: Building.Value) throws -> UInt64 {
    try Building.hashOne(state, 5 as UInt32, Integer<UInt32>.Hash.self)
}

@Test func genericCodeHashesOneValueByTheImplsOwnHashOneOrRusts() throws {
    #expect(try hashedThrough(OwnHashOne.self, 0) == 99)
    #expect(OwnHashOne.ran == 1)
    let state = RandomState()
    let rusts = try keyed(state.k0, state.k1, 5, Integer<UInt32>.Hash.self)
    #expect(try hashedThrough(RandomState.BuildHasher.self, state) == rusts)
}
