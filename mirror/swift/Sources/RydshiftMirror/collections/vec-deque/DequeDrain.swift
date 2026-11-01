/// A deque drain: the removed items, and the tail put back after the items left in the drain
/// are dropped. Forgetting it leaves only the prefix, as Rust's leaking drain does.
public final class DequeDrain<Item>: Iter<Item> {
    let deque: VecDeque<Item>
    let drained: Elements<Item>
    let tail: [Item]

    init(_ deque: VecDeque<Item>, _ positions: Range<Swift.Int>) {
        self.deque = deque
        let elements = deque.elements
        drained = Elements(Array(elements[positions]), .sequential)
        tail = Array(elements[positions.upperBound...])
        deque.replaceAll(Array(elements[..<positions.lowerBound]))
    }

    override public func next() throws(Panic) -> Item? { try drained.next() }
    override public func nextBack() throws(Panic) -> Item? { try drained.nextBack() }
    override public func sizeHint() throws(Panic) -> SizeHint { try drained.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try drained.len() }
    override public var trustedLen: Swift.Bool { true }

    override public func drop() throws(Panic) {
        drained.dropItem = dropItem
        try Panics.withCleanup({ () throws(Panic) in try drained.drop() }) { () throws(Panic) in
            deque.replaceAll(deque.elements + tail)
        }
    }
}
