/// The room of a vector past its length, which `spare_capacity_mut` lends and `set_len` takes
/// elements from or leaves them in: the slots from `start` on, each an element where one was
/// written.
final class VecSpare<Held> {
    var start: Swift.Int
    let slots: Vec<Held?>

    init(start: Swift.Int, growth: VecGrowth) {
        self.start = start
        slots = Vec(elements: [], growth: growth)
    }

    /// The slots as they are past `length` elements, `count` of them.
    func moved(to length: Swift.Int, count: Swift.Int) {
        if start < length {
            slots.elements.removeFirst(Swift.min(length - start, slots.elements.count))
        } else if start > length {
            slots.elements.insert(contentsOf: repeatElement(nil, count: start - length), at: 0)
        }
        start = length
        let held = slots.elements.count
        if held < count {
            slots.elements.append(contentsOf: repeatElement(nil, count: count - held))
        } else {
            slots.elements.removeLast(held - count)
        }
    }
}

extension Vec {
    /// Held untyped, as a vector's slots are a vector themselves.
    private var spareSlots: VecSpare<Held> {
        if let held = spare as? VecSpare<Held> { return held }
        let made = VecSpare<Held>(start: elements.count, growth: growth)
        spare = made
        return made
    }

    /// `Vec::spare_capacity_mut`. No memory is lent for elements of no size, whose room has no
    /// end.
    public func spareCapacityMut() -> Vec<Held?> {
        let room = capacity - len
        let held = spareSlots
        held.moved(to: elements.count, count: Swift.Int(exactly: room) ?? 0)
        return held.slots
    }

    /// `Vec::set_len`: no element is dropped, and those past the length are what was written
    /// there. A slot never written is one of a type that may hold nothing, as a `MaybeUninit`.
    public func setLen(_ length: Swift.UInt) {
        let length = Swift.Int(length)
        let held = spareSlots
        let count = elements.count
        let slots = held.slots
        if length < count {
            held.moved(to: count, count: Swift.max(0, held.start + slots.elements.count - count))
            let left = elements[length...].map { (element: Held) -> Held? in element }
            elements.removeLast(count - length)
            slots.elements.insert(contentsOf: left, at: 0)
        } else {
            held.moved(to: count, count: Swift.max(length - count, slots.elements.count))
            let written = slots.elements.prefix(length - count).map { (slot: Held?) -> Held in
                if let slot { return slot }
                guard let nothing = (Held.self as? any ExpressibleByNilLiteral.Type)?.init(nilLiteral: ()) as? Held
                else { fatalError("rydshift: a vector's length set past the elements written") }
                return nothing
            }
            elements.append(contentsOf: written)
            slots.elements.removeFirst(length - count)
        }
        held.start = length
    }
}
