/// A deque drain, as Rust's: while it lives the deque holds only what is before the drained
/// elements; it reads the elements where they are, and its drop drops those it did not give, then
/// joins what was before them and after them by moving the shorter part. Forgetting it leaves only
/// the prefix, as Rust's leaking drain does. Zero-sized elements, which the deque holds in order,
/// are set aside while it lives.
public final class DequeDrain<Item>: Iter<Item> {
    let deque: VecDeque<Item>
    let start: Swift.Int
    let drainLength: Swift.Int
    let tailLength: Swift.Int
    var index: Swift.Int
    var remaining: Swift.Int
    /// The zero-sized elements drained, and those after them.
    var zeroDrained: [Item] = []
    var zeroTail: [Item] = []

    init(_ deque: VecDeque<Item>, _ positions: Range<Swift.Int>) {
        self.deque = deque
        let original = deque.count
        start = positions.lowerBound
        drainLength = positions.count
        tailLength = original - positions.upperBound
        index = positions.lowerBound
        remaining = positions.count
        if deque.zeroSized {
            zeroDrained = (positions.lowerBound..<positions.upperBound).map(deque.element)
            zeroTail = (positions.upperBound..<original).map(deque.element)
            deque.ring.removeLast(original - positions.lowerBound)
        }
        deque.count = positions.lowerBound
    }

    /// The element `position` of the deque as it was, taken out of its slot.
    func taken(_ position: Swift.Int) -> Item {
        if deque.zeroSized { return zeroDrained[position - start] }
        let slot = deque.slot(position)
        let element = deque.held(slot)
        deque.ring[slot] = nil
        return element
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard remaining > 0 else { return nil }
        let element = taken(index)
        index += 1
        remaining -= 1
        return element
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard remaining > 0 else { return nil }
        remaining -= 1
        return taken(index + remaining)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (Swift.UInt(remaining), Swift.UInt(remaining)) }
    override func lenImpl() throws(Panic) -> Swift.UInt { Swift.UInt(remaining) }
    override var trustedLenImpl: Swift.Bool { true }

    override func dropImpl() throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in
            guard let dropItem else { return }
            var left: [Item] = []
            while remaining > 0 {
                left.append(taken(index))
                index += 1
                remaining -= 1
            }
            try Panics.dropAll(left, dropItem)
        }) { () throws(Panic) in joined() }
    }

    /// Rust's `join_head_and_tail_wrapping`: the part before the drained elements moved up to
    /// what follows them, or that part moved down to it, whichever is shorter.
    func joined() {
        let headLength = deque.count
        let newLength = headLength + tailLength
        if deque.zeroSized {
            deque.ring.append(contentsOf: zeroTail)
            deque.count = newLength
            return
        }
        if headLength != 0 && tailLength != 0 {
            if headLength < tailLength {
                deque.wrapCopy(deque.head, deque.slot(drainLength), headLength)
            } else {
                deque.wrapCopy(deque.slot(headLength + drainLength), deque.slot(headLength), tailLength)
            }
        }
        if newLength == 0 {
            deque.head = 0
        } else if headLength < tailLength {
            deque.head = deque.slot(drainLength)
        }
        deque.count = newLength
    }
}
