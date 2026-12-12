// A table whose entries iterate in the order they were inserted: that of a map of `RandomState`,
// whose hashes no program sees, so that order is one of those Rust gives. An island keeps such a
// map so too, which makes one the same map on either side of its boundary. An item takes the next
// bucket in turn, so every walk of the buckets goes in that order; lookups go through an index of
// the items' hashes, and the table hashes only where it grows, every item before any moves.

/// Where the items of a table in insertion order are: each bucket's hash, and an index of them by
/// hash, probed slot by slot, of twice as many slots as buckets.
struct InsertedIndex {
    /// The bucket the next item takes.
    var next = 0
    var hashes: [UInt64]
    /// One more than the bucket each slot indexes; 0 for a free slot.
    var places: [Swift.Int]

    init(buckets: Swift.Int) {
        hashes = [UInt64](repeating: 0, count: buckets)
        places = [Swift.Int](repeating: 0, count: buckets * 2)
    }

    /// The slot after `slot`, and the one a hash is looked for from.
    func after(_ slot: Swift.Int) -> Swift.Int { (slot + 1) & (places.count - 1) }
    func home(_ hash: UInt64) -> Swift.Int { Swift.Int(truncatingIfNeeded: hash) & (places.count - 1) }

    /// Indexes the item of `hash` in bucket `index`.
    mutating func add(_ hash: UInt64, _ index: Swift.Int) {
        hashes[index] = hash
        var slot = home(hash)
        while places[slot] != 0 { slot = after(slot) }
        places[slot] = index + 1
    }

    /// Takes the item in bucket `index` out, moving those after it back where they can be, so no
    /// slot is left marked.
    mutating func remove(_ index: Swift.Int) {
        var hole = home(hashes[index])
        while places[hole] != index + 1 { hole = after(hole) }
        var slot = after(hole)
        while places[slot] != 0 {
            let wanted = home(hashes[places[slot] - 1])
            let stays = hole <= slot ? hole < wanted && wanted <= slot : hole < wanted || wanted <= slot
            if !stays {
                places[hole] = places[slot]
                hole = slot
            }
            slot = after(slot)
        }
        places[hole] = 0
    }

    /// The earliest bucket past `bucket` whose item is of `hash`.
    func earliest(_ hash: UInt64, past bucket: Swift.Int) -> Swift.Int? {
        if places.isEmpty { return nil }
        var found: Swift.Int? = nil
        var slot = home(hash)
        while places[slot] != 0 {
            let index = places[slot] - 1
            if hashes[index] == hash, index > bucket, index < found ?? Swift.Int.max { found = index }
            slot = after(slot)
        }
        return found
    }

    /// Indexes the first `count` buckets again, by the hashes they hold.
    mutating func reindex(_ count: Swift.Int) {
        next = count
        for slot in places.indices { places[slot] = 0 }
        for index in 0..<count { add(hashes[index], index) }
    }
}

extension RawTable {
    /// A table in insertion order of `buckets` buckets, none of them full.
    static func insertedOfBuckets(
        _ group: TableGroup, _ itemSize: Swift.Int?, _ buckets: Swift.Int
    ) -> RawTable<Element> {
        RawTable(
            group, itemSize, buckets - 1, [], [Element?](repeating: nil, count: buckets),
            growthLeft: bucketMaskToCapacity(buckets - 1), inserted: InsertedIndex(buckets: buckets))
    }

    /// The bucket of the item of `hash` that `eq` accepts, asked of those of that hash in the order
    /// they were inserted.
    func findInserted(
        _ hash: UInt64, _ index: InsertedIndex, _ eq: (Element) throws(Panic) -> Swift.Bool
    ) throws(Panic) -> Swift.Int? {
        var past = -1
        while let found = index.earliest(hash, past: past) {
            if try eq(item(found)) { return found }
            past = found
        }
        return nil
    }

    /// Writes an item of `hash` into the next bucket, which the table has room for.
    func place(_ hash: UInt64, _ item: Element) -> Swift.Int {
        if inserted?.next == buckets { compact() }
        let index = inserted?.next ?? 0
        inserted?.next = index + 1
        inserted?.add(hash, index)
        slots[index] = item
        items += 1
        growthLeft -= 1
        return index
    }

    /// Moves every item down to the first buckets, in order, so the rest are free to take.
    func compact() {
        var kept = 0
        for index in 0..<buckets {
            guard let moved = slots[index] else { continue }
            if index != kept {
                slots[kept] = moved
                slots[index] = nil
                if let hash = inserted?.hashes[index] { inserted?.hashes[kept] = hash }
            }
            kept += 1
        }
        inserted?.reindex(kept)
    }

    /// Takes the item of bucket `index` out.
    func eraseInserted(_ index: Swift.Int) -> Element {
        let removed = item(index)
        inserted?.remove(index)
        slots[index] = nil
        if inserted?.next == index + 1 { inserted?.next = index }
        items -= 1
        growthLeft += 1
        return removed
    }

    /// Moves every item, in order, into a table for `capacity`. Every one is hashed first, so a
    /// hash that panics leaves the table as it was; the hashes the table keeps place them.
    func resizeInserted(_ capacity: Swift.Int, _ hasher: (Element) throws(Panic) -> UInt64) throws(Panic) {
        let full = fullIndices()
        for index in full { _ = try hasher(item(index)) }
        let next = try emptyAlike(capacity)
        for index in full {
            if let hash = inserted?.hashes[index] { _ = next.place(hash, item(index)) }
        }
        adopt(next)
    }
}
