/// `hash_map::Drain` and `hash_set::Drain`: what a table gave up, in the order it iterates. Its
/// drop drops what it still holds as hashbrown's `RawDrain` does, in order: one that panics leaves
/// the rest undropped, and the table it drained with no buckets, since the drain never gives the
/// table back.
public final class TableDrain<Item>: Iter<Item> {
    let items: [Item]
    var front = 0
    /// What leaves the drained table with no buckets.
    let forsaken: () -> Void

    init(_ items: [Item], _ forsaken: @escaping () -> Void) {
        self.items = items
        self.forsaken = forsaken
    }

    override var heldItems: [Item]? { Swift.Array(items[front...]) }

    override func nextImpl() throws(Panic) -> Item? {
        guard front < items.count else { return nil }
        defer { front += 1 }
        return items[front]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let left = Swift.UInt(items.count - front)
        return (left, left)
    }

    override func dropImpl() throws(Panic) {
        while front < items.count {
            let item = items[front]
            front += 1
            do {
                try discard(item)
            } catch let panic {
                forsaken()
                throw panic
            }
        }
    }
}
