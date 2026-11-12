/// What a tree gives up by value, front to back: `btree_map::IntoIter`, and the set's, which is
/// the map's of its keys. It knows how many it holds, and is no `TrustedLen`. Its drop drops
/// what it still holds, front to back; once one panics, the rest are dropped as the panic
/// unwinds, as Rust's `DropGuard` goes on.
public final class TreeIntoIter<Item>: Iter<Item> {
    let items: [Item]
    var front = 0
    var back: Swift.Int

    init(_ items: [Item]) {
        self.items = items
        back = items.count
    }

    override var heldItems: [Item]? { Swift.Array(items[front..<back]) }

    override func nextImpl() throws(Panic) -> Item? {
        guard front < back else { return nil }
        defer { front += 1 }
        return items[front]
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard front < back else { return nil }
        back -= 1
        return items[back]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        let left = Swift.UInt(back - front)
        return (left, left)
    }

    override func dropImpl() throws(Panic) {
        let left = Array(items[front..<back])
        front = back
        guard let dropItem else { return }
        try Panics.dropAll(left, dropItem)
    }
}
