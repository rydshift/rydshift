/// hashbrown's `RawTable`, byte for byte: its control bytes, the buckets they describe, how a
/// hash probes them, where an item goes, when the table grows or rehashes in place, and the order
/// it iterates in, which is a map's. One that keeps its items in the order they were inserted has
/// an index in place of control bytes (`InsertedTable.swift`).
final class RawTable<Element> {
    let group: TableGroup
    /// The size of an item, which sets how many buckets a small table starts with; absent where
    /// nothing can tell it, as for an item of four bytes or more.
    let itemSize: Swift.Int?
    /// One less than the number of buckets; 0 for the table of no buckets.
    var bucketMask: Swift.Int
    /// A byte per bucket, then the first group's bytes again, so a group read past the end wraps.
    var ctrl: [UInt8]
    var slots: [Element?]
    var items: Swift.Int
    var growthLeft: Swift.Int
    /// Where the items are, for a table in insertion order.
    var inserted: InsertedIndex?
    /// The table this one is a copy of, lent to generic code that holds the items otherwise,
    /// which takes this one's items back once the borrow ends (`HashMapLent.swift`).
    var origin: AnyObject?
    /// Where its buckets lie, once the program reads where (`ElementPlaces.swift`).
    lazy var elementsLying = ElementLying()

    init(
        _ group: TableGroup, _ itemSize: Swift.Int?, _ bucketMask: Swift.Int, _ ctrl: [UInt8], _ slots: [Element?],
        items: Swift.Int = 0, growthLeft: Swift.Int = 0, inserted: InsertedIndex? = nil
    ) {
        self.group = group
        self.itemSize = itemSize
        self.bucketMask = bucketMask
        self.ctrl = ctrl
        self.slots = slots
        self.items = items
        self.growthLeft = growthLeft
        self.inserted = inserted
    }

    /// The table of no buckets: one group of `empty` bytes that no item is ever written to.
    static func empty(
        _ group: TableGroup, _ itemSize: Swift.Int?, inInsertionOrder: Swift.Bool = false
    ) -> RawTable<Element> {
        if inInsertionOrder {
            return RawTable(group, itemSize, 0, [], [], inserted: InsertedIndex(buckets: 0))
        }
        return RawTable(group, itemSize, 0, [UInt8](repeating: TableGroup.empty, count: group.width), [])
    }

    /// A table of `buckets` buckets, all of them `empty`.
    static func ofBuckets(_ group: TableGroup, _ itemSize: Swift.Int?, _ buckets: Swift.Int) -> RawTable<Element> {
        RawTable(
            group, itemSize, buckets - 1,
            [UInt8](repeating: TableGroup.empty, count: buckets + group.width),
            [Element?](repeating: nil, count: buckets),
            growthLeft: bucketMaskToCapacity(buckets - 1))
    }

    /// A table for `capacity` items (`with_capacity`).
    static func withCapacity(
        _ capacity: Swift.Int, _ group: TableGroup, _ itemSize: Swift.Int?, inInsertionOrder: Swift.Bool = false
    ) throws(Panic) -> RawTable<Element> {
        if capacity == 0 { return empty(group, itemSize, inInsertionOrder: inInsertionOrder) }
        let buckets = try capacityToBuckets(capacity, group, itemSize)
        return inInsertionOrder
            ? insertedOfBuckets(group, itemSize, buckets) : ofBuckets(group, itemSize, buckets)
    }

    /// An empty table for `capacity` items that orders them as this one does.
    func emptyAlike(_ capacity: Swift.Int) throws(Panic) -> RawTable<Element> {
        try RawTable.withCapacity(capacity, group, itemSize, inInsertionOrder: inserted != nil)
    }

    /// Leaves the table no buckets.
    func forsake() {
        adopt(RawTable.empty(group, itemSize, inInsertionOrder: inserted != nil))
    }

    /// The table with each item made another by `each`, in the same bucket.
    func mapped<Mapped, Failure: Swift.Error>(_ each: (Element) throws(Failure) -> Mapped) throws(Failure) -> RawTable<Mapped> {
        var slots: [Mapped?] = []
        slots.reserveCapacity(self.slots.count)
        for slot in self.slots {
            if let item = slot {
                slots.append(try each(item))
            } else {
                slots.append(nil)
            }
        }
        return RawTable<Mapped>(
            group, itemSize, bucketMask, ctrl, slots, items: items, growthLeft: growthLeft, inserted: inserted)
    }

    var buckets: Swift.Int { bucketMask + 1 }

    var capacity: Swift.Int { items + growthLeft }

    /// The item of the full bucket `index`.
    func item(_ index: Swift.Int) -> Element {
        guard let item = slots[index] else { preconditionFailure("a full bucket of a hash table holds no item") }
        return item
    }

    /// Sets a control byte, and its copy past the end when it is among the first group's.
    func setCtrl(_ index: Swift.Int, _ byte: UInt8) {
        let mirrored = ((index - group.width) & bucketMask) + group.width
        ctrl[index] = byte
        ctrl[mirrored] = byte
    }

    /// The bucket `offset` bytes into the group read at `position`.
    func bucket(_ position: Swift.Int, _ offset: Swift.Int) -> Swift.Int {
        (position + offset) & bucketMask
    }

    /// Where a hash reads its first group: `h1`, the hash as a `usize`, within the table.
    func probeStart(_ hash: UInt64) -> Swift.Int {
        Swift.Int(truncatingIfNeeded: hash) & bucketMask
    }

    /// The bucket of the item `eq` accepts among those of `hash`'s tag, asking it in probe order.
    func find(_ hash: UInt64, _ eq: (Element) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Int? {
        if let inserted { return try findInserted(hash, inserted, eq) }
        let tag = tagOf(hash)
        var position = probeStart(hash)
        var stride = group.width
        while true {
            for offset in group.matchTag(ctrl, position, tag) {
                let index = bucket(position, offset)
                if let item = slots[index], try eq(item) { return index }
            }
            if group.hasEmpty(ctrl, position) { return nil }
            position = (position + stride) & bucketMask
            stride += group.width
        }
    }

    /// A bucket the first group's read lands on that holds an item, in a table smaller than a
    /// group, gives way to the first free bucket of the table (`fix_insert_index`).
    func fixInsertIndex(_ index: Swift.Int) -> Swift.Int {
        if TableGroup.byte(ctrl, index) & 0x80 != 0 { return index }
        return group.firstSpecial(ctrl, 0) ?? index
    }

    /// The free bucket `hash` would be inserted in (`find_insert_index`).
    func findInsertIndex(_ hash: UInt64) -> Swift.Int {
        var position = probeStart(hash)
        var stride = group.width
        while true {
            if let offset = group.firstSpecial(ctrl, position) {
                return fixInsertIndex(bucket(position, offset))
            }
            position = (position + stride) & bucketMask
            stride += group.width
        }
    }

    /// The bucket of the item `eq` accepts, or the free bucket an item of `hash` goes in, found
    /// in one probe (`find_or_find_insert_index_inner`): a match ends it, and so does a group
    /// with an `empty` byte once a free bucket is known. A table in insertion order answers the
    /// next bucket, whatever the hash.
    func findOrInsertIndex(
        _ hash: UInt64, _ eq: (Element) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> (found: Swift.Bool, index: Swift.Int) {
        if let inserted {
            if let found = try findInserted(hash, inserted, eq) { return (true, found) }
            return (false, inserted.next)
        }
        let tag = tagOf(hash)
        var insertIndex: Swift.Int? = nil
        var position = probeStart(hash)
        var stride = group.width
        while true {
            for offset in group.matchTag(ctrl, position, tag) {
                let index = bucket(position, offset)
                if let item = slots[index], try eq(item) { return (true, index) }
            }
            if insertIndex == nil, let offset = group.firstSpecial(ctrl, position) {
                insertIndex = bucket(position, offset)
            }
            if let free = insertIndex, group.hasEmpty(ctrl, position) {
                return (false, fixInsertIndex(free))
            }
            position = (position + stride) & bucketMask
            stride += group.width
        }
    }

    /// Writes an item of `hash` into the free bucket `index` (`insert_at_index`).
    func insert(at index: Swift.Int, _ hash: UInt64, _ item: Element) {
        if inserted != nil {
            _ = place(hash, item)
            return
        }
        if ctrl[index] == TableGroup.empty { growthLeft -= 1 }
        setCtrl(index, tagOf(hash))
        slots[index] = item
        items += 1
    }

    /// Inserts an item a reserve has made room for, wherever its hash finds a free bucket
    /// (`insert_no_grow`).
    @discardableResult
    func insertNoGrow(_ hash: UInt64, _ item: Element) -> Swift.Int {
        if inserted != nil { return place(hash, item) }
        let index = findInsertIndex(hash)
        insert(at: index, hash, item)
        return index
    }

    /// Frees bucket `index`. Its control byte is `empty` unless a probe could have passed it
    /// without meeting an `empty` byte, which every byte of the group around it being full would
    /// allow; it is `deleted` then, and does not give room back.
    @discardableResult
    func erase(_ index: Swift.Int) -> Element {
        if inserted != nil { return eraseInserted(index) }
        let before = (index - group.width) & bucketMask
        let unbroken = group.trailingNonEmpty(ctrl, before) + group.leadingNonEmpty(ctrl, index) >= group.width
        if !unbroken { growthLeft += 1 }
        setCtrl(index, unbroken ? TableGroup.deleted : TableGroup.empty)
        items -= 1
        let removed = item(index)
        slots[index] = nil
        return removed
    }

    /// The buckets that hold items, in the order a table iterates: by index.
    func fullIndices() -> [Swift.Int] {
        var indices: [Swift.Int] = []
        if items == 0 { return indices }
        if let inserted { return (0..<inserted.next).filter { (index: Swift.Int) in slots[index] != nil } }
        var position = 0
        while position < buckets {
            for offset in group.matchFull(ctrl, position) { indices.append(position + offset) }
            position += group.width
        }
        return indices
    }

    /// Every bucket `empty`, and the room of an empty table (`clear_no_drop`).
    func clearNoDrop() {
        if bucketMask != 0 {
            ctrl = [UInt8](repeating: TableGroup.empty, count: ctrl.count)
            slots = [Element?](repeating: nil, count: slots.count)
            inserted?.reindex(0)
        }
        items = 0
        growthLeft = bucketMaskToCapacity(bucketMask)
    }

    /// Takes the buckets of `source`, which replace what the table held.
    func adopt(_ source: RawTable<Element>) {
        bucketMask = source.bucketMask
        ctrl = source.ctrl
        slots = source.slots
        items = source.items
        growthLeft = source.growthLeft
        inserted = source.inserted
    }

    /// Moves every item into a table for `capacity`, hashing each in order of its bucket. A
    /// hash that panics leaves the table as it was.
    func resize(_ capacity: Swift.Int, _ hasher: (Element) throws(Panic) -> UInt64) throws(Panic) {
        if inserted != nil { return try resizeInserted(capacity, hasher) }
        let next = try emptyAlike(capacity)
        for index in fullIndices() {
            let moved = item(index)
            let hash = try hasher(moved)
            let target = next.findInsertIndex(hash)
            next.setCtrl(target, tagOf(hash))
            next.slots[target] = moved
        }
        next.growthLeft -= items
        next.items = items
        adopt(next)
    }

    /// Whether buckets `first` and `second` are in the same group of `hash`'s probe.
    func inSameGroup(_ first: Swift.Int, _ second: Swift.Int, _ hash: UInt64) -> Swift.Bool {
        let start = probeStart(hash)
        let groupOf = { (index: Swift.Int) -> Swift.Int in ((index - start) & self.bucketMask) / self.group.width }
        return groupOf(first) == groupOf(second)
    }

    /// Every full byte `deleted` and every other `empty`, then the copy past the end.
    func prepareRehashInPlace() {
        let width = group.width
        for index in 0..<buckets {
            ctrl[index] = TableGroup.full(ctrl[index]) ? TableGroup.deleted : TableGroup.empty
        }
        if buckets < width {
            for index in 0..<buckets { ctrl[width + index] = ctrl[index] }
        } else {
            for index in 0..<width { ctrl[buckets + index] = ctrl[index] }
        }
    }

    /// Rehashes every item into the buckets it has, which frees those `deleted` bytes held.
    /// Each item moves to the first free bucket of its probe unless that is in the group it is
    /// in; one taken by an item not yet rehashed swaps with it. A hash that panics frees every
    /// item not yet rehashed, in order of its bucket, dropping each by `dropItem` as it unwinds.
    func rehashInPlace(
        _ hasher: (Element) throws(Panic) -> UInt64, _ dropItem: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) {
        prepareRehashInPlace()
        do {
            for index in 0..<buckets where ctrl[index] == TableGroup.deleted {
                while let moved = slots[index] {
                    let hash = try hasher(moved)
                    let target = findInsertIndex(hash)
                    if inSameGroup(index, target, hash) {
                        setCtrl(index, tagOf(hash))
                        break
                    }
                    let previous = ctrl[target]
                    setCtrl(target, tagOf(hash))
                    if previous == TableGroup.empty {
                        setCtrl(index, TableGroup.empty)
                        slots[target] = moved
                        slots[index] = nil
                        break
                    }
                    slots[index] = slots[target]
                    slots[target] = moved
                }
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                for index in 0..<buckets where ctrl[index] == TableGroup.deleted {
                    setCtrl(index, TableGroup.empty)
                    let freed = slots[index]
                    slots[index] = nil
                    items -= 1
                    if let dropItem, let freed { try dropItem(freed) }
                }
                growthLeft = bucketMaskToCapacity(bucketMask) - items
            }
            throw panic
        }
        growthLeft = bucketMaskToCapacity(bucketMask) - items
    }

    /// Makes room for `additional` more items (`reserve`). Without it, a table at most half full
    /// of its capacity rehashes in place, and any other moves to one of the next size; only a
    /// rehash in place drops items, those a hash that panics leaves unplaced. Room that cannot be
    /// counted or laid out panics as hashbrown's does.
    func reserve(
        _ additional: Swift.UInt, _ hasher: (Element) throws(Panic) -> UInt64,
        _ dropItem: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        if try !tryReserve(additional, hasher, dropItem) { try capacityOverflow() }
    }

    /// `try_reserve`: as `reserve`, but whether the room fits, the table left as it was where it
    /// does not.
    func tryReserve(
        _ additional: Swift.UInt, _ hasher: (Element) throws(Panic) -> UInt64,
        _ dropItem: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Swift.Bool {
        if additional <= Swift.UInt(growthLeft) { return true }
        let (newItems, overflowed) = Swift.UInt(items).addingReportingOverflow(additional)
        if overflowed { return false }
        let fullCapacity = bucketMaskToCapacity(bucketMask)
        // A table in insertion order leaves no `deleted` bytes, so it has no room to win back.
        if inserted == nil, newItems <= Swift.UInt(fullCapacity / 2) {
            try rehashInPlace(hasher, dropItem)
            return true
        }
        let capacity = Swift.max(newItems, Swift.UInt(fullCapacity + 1))
        guard checkedBuckets(capacity, group, itemSize) != nil, let counted = Swift.Int(exactly: capacity) else {
            return false
        }
        try resize(counted, hasher)
        return true
    }

    /// Shrinks the table as far as it holds `minimum` and its items (`shrink_to`).
    func shrink(to minimum: Swift.Int, _ hasher: (Element) throws(Panic) -> UInt64) throws(Panic) {
        let wanted = Swift.max(items, minimum)
        if wanted == 0 {
            forsake()
            return
        }
        // A size whose buckets cannot be counted leaves the table as it is, as one it fits does.
        guard let shrunk = checkedBuckets(Swift.UInt(wanted), group, itemSize), shrunk < buckets else { return }
        if items == 0 {
            adopt(try emptyAlike(wanted))
        } else {
            try resize(wanted, hasher)
        }
    }

    /// A table of the same buckets and control bytes, its items made by `copy` in order of
    /// their buckets.
    func cloned(_ copy: (Element) throws(Panic) -> Element) throws(Panic) -> RawTable<Element> {
        var copies = [Element?](repeating: nil, count: slots.count)
        for index in fullIndices() { copies[index] = try copy(item(index)) }
        return RawTable(
            group, itemSize, bucketMask, ctrl, copies, items: items, growthLeft: growthLeft, inserted: inserted)
    }
}

/// The tag a full bucket's control byte holds: the top seven bits of its hash.
func tagOf(_ hash: UInt64) -> UInt8 {
    UInt8(truncatingIfNeeded: hash >> 57) & 0x7F
}

/// The items a table of `bucketMask` holds before it grows: all but one bucket in eight.
func bucketMaskToCapacity(_ bucketMask: Swift.Int) -> Swift.Int {
    bucketMask < 8 ? bucketMask : (bucketMask + 1) / 8 * 7
}

/// hashbrown's panic where the room asked for cannot be counted.
func capacityOverflow() throws(Panic) -> Never {
    try Panics.raise("Hash table capacity overflow", at: StdLocations.current.collections.hashTableCapacityOverflow)
}

/// `capacity_to_buckets`, then `calculate_layout_for`: the buckets a table needs for `capacity`
/// items, or nil where the count of them or the table's bytes overflow, in `usize` as Rust counts
/// them. A table whose items' size was not handed is laid out unchecked, as a vector's room is.
func checkedBuckets(_ capacity: Swift.UInt, _ group: TableGroup, _ itemSize: Swift.Int?) -> Swift.Int? {
    var buckets: Swift.UInt
    if capacity < 15 {
        // A small table of small items rounds up so its buckets fill a group.
        let size = itemSize ?? 4
        let minimum =
            group.width == 16 && size <= 1
            ? 14
            : (group.width == 16 && size <= 3) || (group.width == 8 && size <= 1) ? 7 : 3
        let wanted = Swift.max(minimum, Swift.Int(capacity))
        buckets = wanted < 4 ? 4 : wanted < 8 ? 8 : 16
    } else {
        let (eightfold, overflowed) = capacity.multipliedReportingOverflow(by: 8)
        if overflowed { return nil }
        let adjusted = eightfold / 7
        buckets = 1
        while buckets < adjusted { buckets <<= 1 }
    }
    if let itemSize {
        // The control bytes are aligned to a group, past the items.
        let align = Swift.UInt(group.width)
        let (items, itemsOverflowed) = Swift.UInt(itemSize).multipliedReportingOverflow(by: buckets)
        let (padded, paddedOverflowed) = items.addingReportingOverflow(align - 1)
        if itemsOverflowed || paddedOverflowed { return nil }
        let (length, lengthOverflowed) = (padded & ~(align - 1)).addingReportingOverflow(buckets + align)
        if lengthOverflowed || length > Swift.UInt(Swift.Int.max) - (align - 1) { return nil }
    }
    return Swift.Int(exactly: buckets)
}

/// The buckets a table needs for `capacity` items, panicking as hashbrown does where they overflow.
func capacityToBuckets(_ capacity: Swift.Int, _ group: TableGroup, _ itemSize: Swift.Int?) throws(Panic) -> Swift.Int {
    guard let buckets = checkedBuckets(Swift.UInt(capacity), group, itemSize) else { try capacityOverflow() }
    return buckets
}
