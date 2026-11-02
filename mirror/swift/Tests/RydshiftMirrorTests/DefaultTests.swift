import Testing

@testable import RydshiftMirror

// Each capacity is what Rust's table gives once it holds one entry, on x86-64 for a wide group
// and on AArch64 for NEON.
@Test(.stdLocations) func aDefaultMapGrowsAsOneWithTheHasherOfItsState() throws {
    typealias Made = HashMap<UInt32, UInt8, Seen>.Default<
        Seen.Default, Integer<UInt32>.Hash, Primitive<UInt32>, SeenBuilding, TableGroup.Wide,
        TableItems.Wider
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
    #expect(try capacity(TableGroup.Wide.self, TableItems.UpToOne.self) == 14)
    #expect(try capacity(TableGroup.Wide.self, TableItems.UpToThree.self) == 7)
    #expect(try capacity(TableGroup.Wide.self, TableItems.Wider.self) == 3)
    #expect(try capacity(TableGroup.Neon.self, TableItems.UpToOne.self) == 7)
    #expect(try capacity(TableGroup.Neon.self, TableItems.UpToThree.self) == 3)
}

@Test(.stdLocations) func aDefaultSetIsEmpty() throws {
    let set = try HashSet<UInt8, Seen>.Default<
        Seen.Default, Integer<UInt8>.Hash, Primitive<UInt8>, SeenBuilding, TableGroup.Wide, TableItems.UpToOne
    >.default()
    #expect(set.isEmpty)
    #expect(try set.insert(4))
    #expect(set.capacity == 14)
}

@Test(.stdLocations) func emptyTextAndSlicesAreTheDefaults() throws {
    #expect(try Str.Default.default() == Str(""))
    #expect(try Slices<Int32>.Default.default().isEmpty)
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
