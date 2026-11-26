/// The items of a collection's iterator, taken when it was made, front to back: those of a hash
/// table in the order it iterates, of a tree in order. Its hint is exact where the Rust type's is,
/// and what a hash table gives up it drops as hashbrown's does.
public final class Listed<Item>: Iter<Item> {
    let items: [Item]
    let counted: Swift.Bool
    var front = 0
    var back: Swift.Int

    init(_ items: [Item], counted: Swift.Bool = true) {
        self.items = items
        self.counted = counted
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
        guard counted else { return (0, nil) }
        let left = Swift.UInt(back - front)
        return (left, left)
    }

    /// The drop of what a hash table gives up: the items it still holds, in order, the rest
    /// undropped once one panics, as hashbrown's `RawIntoIter` drops them.
    override func dropImpl() throws(Panic) {
        let left = items[front..<back]
        front = back
        for item in left { try discard(item) }
    }
}
