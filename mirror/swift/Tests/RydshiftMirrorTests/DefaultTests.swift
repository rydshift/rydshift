import Testing

@testable import RydshiftMirror

/// Items of one byte.
private enum OneByte: SortLayoutKind {
    static var layout: SortLayout { SortLayout(size: 1, copy: true, freeze: true) }
    static var rust: RustLayout { RustLayout(size: 1, align: 1) }
}

/// Items of three bytes.
private enum ThreeBytes: SortLayoutKind {
    static var layout: SortLayout { SortLayout(size: 3, copy: true, freeze: true) }
    static var rust: RustLayout { RustLayout(size: 3, align: 1) }
}

/// Items of four bytes.
private enum FourBytes: SortLayoutKind {
    static var layout: SortLayout { SortLayout(size: 4, copy: true, freeze: true) }
    static var rust: RustLayout { RustLayout(size: 4, align: 4) }
}

private enum Three: ConstValue {
    static func value() -> Swift.UInt { 3 }
}

nonisolated(unsafe) private var defaultCount: Int32 = 0
nonisolated(unsafe) private var defaultDrops: [Int32] = []

private enum FailingDefault: DefaultWitness {
    typealias Value = Int32

    static func `default`() throws(Panic) -> Int32 {
        let value = defaultCount
        defaultCount += 1
        if value == 2 { try Panics.raise("default failed", at: testPanicLocation) }
        return value
    }
}

private enum DefaultGlue: DropGlue {
    typealias Value = Int32

    static func drop(_ value: Int32) throws(Panic) { defaultDrops.append(value) }
}


// Each capacity is what Rust's table gives once it holds one entry, on x86-64 for a wide group
// and on AArch64 for NEON.
@Test(.stdLocations) func aDefaultMapGrowsAsOneWithTheHasherOfItsState() throws {
    typealias Made = HashMap<UInt32, UInt8, Seen>.Default<
        Seen.Default, Integer<UInt32>.Hash, Primitive<UInt32>, SeenBuilding, TableGroup.Wide,
        TableItems.Missing
    >
    let map = try Made.default()
    #expect(map.len == 0)
    #expect(map.capacity == 0)
    _ = try map.insert(7, 1)
    #expect(map.capacity == 3)
    let seen: HashMap<UInt32, UInt8, Seen> = try seenMap(Integer<UInt32>.Hash.self, Primitive<UInt32>.self, size: 8)
    _ = try seen.insert(7, 1)
    for key in UInt32(0)..<20 {
        _ = try map.insert(key * 3, 0)
        _ = try seen.insert(key * 3, 0)
    }
    #expect(try keys(map) == keys(seen))
}

@Test(.stdLocations) func aDefaultMapStartsAsLargeAsItsItemsAndGroupAsk() throws {
    func capacity<Group: TableGroupKind, Items: TableItemsKind>(_ group: Group.Type, _ items: Items.Type) throws
        -> Swift.UInt
    {
        let map = try HashMap<UInt8, (), RandomState>.Default<
            RandomState.Default, Integer<UInt8>.Hash, Primitive<UInt8>, RandomState.BuildHasher, Group, Items
        >.default()
        _ = try map.insert(1, ())
        return map.capacity
    }
    #expect(try capacity(TableGroup.Wide.self, TableItems.Of<OneByte>.self) == 14)
    #expect(try capacity(TableGroup.Wide.self, TableItems.Of<ThreeBytes>.self) == 7)
    #expect(try capacity(TableGroup.Wide.self, TableItems.Of<FourBytes>.self) == 3)
    #expect(try capacity(TableGroup.Wide.self, TableItems.Missing.self) == 3)
    #expect(try capacity(TableGroup.Neon.self, TableItems.Of<OneByte>.self) == 7)
    #expect(try capacity(TableGroup.Neon.self, TableItems.Of<ThreeBytes>.self) == 3)
}

@Test(.stdLocations) func aDefaultSetIsEmpty() throws {
    let set = try HashSet<UInt8, Seen>.Default<
        Seen.Default, Integer<UInt8>.Hash, Primitive<UInt8>, SeenBuilding, TableGroup.Wide, TableItems.Of<OneByte>
    >.default()
    #expect(set.isEmpty)
    #expect(try set.insert(4))
    #expect(set.capacity == 14)
}

@Test(.stdLocations) func defaultTreesKeepTheDropGlueTheyAreHanded() throws {
    typealias MapDefault = BTreeMap<Int32, Int32>.Default<
        Ordered<Int32>, NoGlue<Int32>, NoGlue<Int32>>
    let map = try MapDefault.default()
    #expect(map.isEmpty)
    _ = try map.insert(1, 10)
    #expect(map.len == 1)

    typealias SetDefault = BTreeSet<Int32>.Default<Ordered<Int32>, NoGlue<Int32>>
    let set = try SetDefault.default()
    #expect(set.isEmpty)
    #expect(try set.insert(2))
}

@Test(.stdLocations) func emptyTextAndSlicesAreTheDefaults() throws {
    #expect(try Str.Default.default() == Str(""))
    #expect(try Slices<Int32>.Default.default().isEmpty)
    #expect(try Tuple1<RustString>.Default<RustString.Default>.default()._0.bytes.isEmpty)
}

@Test func defaultIteratorsAreEmpty() throws {
    let iterator = try Elements<Int32>.Default.default()
    #expect(try iterator.next() == nil)
    #expect(try iterator.sizeHint() == (0, 0))
}

@Test func mutableViewsDefaultToIndependentEmptyPlaces() throws {
    let text = try MutRef<Str>.Default<Str.Default>.default()
    let slice = try MutSlice<Int32>.Default.default()
    #expect(text.value.isEmpty)
    #expect(slice.count == 0)
}

@Test(.stdLocations) func anArrayDefaultPanicDropsTheElementsAlreadyMade() throws {
    defaultCount = 0
    defaultDrops = []
    typealias Made = Arrays<Int32>.Default<FailingDefault, DefaultGlue, Three>
    #expect(panicked { () throws(Panic) in _ = try Made.default() } == "default failed")
    // As Rust's, what was made drops in the reverse of the order it was made.
    #expect(defaultDrops == [1, 0])
}

@Test(.stdLocations) func aDefaultRangeIsEmptyAtZero() throws {
    let range = try RustRange<UInt32>.Default<Integer<UInt32>.Default>.default()
    #expect(range.start == 0)
    #expect(range.end == 0)
    #expect(range.isEmpty)
}

@Test(.stdLocations) func aDefaultLockHoldsItsValuesDefault() throws {
    #expect(try Mutex<Int32>.Default<Integer<Int32>.Default>.default().value == 0)
    #expect(try RwLock<Int32>.Default<Integer<Int32>.Default>.default().value == 0)
    #expect(try Mutex<RustString>.Default<RustString.Default>.default().value.bytes.isEmpty)
}
