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

    override func nextImpl() throws(Panic) -> Item? { try drained.next() }
    override func nextBackImpl() throws(Panic) -> Item? { try drained.nextBack() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try drained.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try drained.len() }
    override var trustedLenImpl: Swift.Bool { true }

    override func dropImpl() throws(Panic) {
        drained.dropItem = dropItem
        try Panics.withCleanup({ () throws(Panic) in try drained.drop() }) { () throws(Panic) in
            deque.replaceAll(deque.elements + tail)
        }
    }
}
