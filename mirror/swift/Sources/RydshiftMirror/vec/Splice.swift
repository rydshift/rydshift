extension Vec {
    /// `splice` by replacements nothing runs to give, an array's or a vector's elements: the
    /// elements the range names given up at once, as a drain gives them, and the replacements
    /// put in their place, where the splice's drop puts them. Its range is the drain's it makes,
    /// checked where that drain's is.
    public func splice<Bounds: SliceBounds>(_ range: Bounds, _ replacements: [T]) throws(Panic)
        -> Elements<T>
    {
        let positions = try range.positions(
            elements.count, at: StdLocations.current.collections.vecDrainRange)
        let taken = Array(elements[positions])
        elements.replaceSubrange(positions, with: replacements)
        return Elements(taken, .sequential)
    }

    /// `splice` of elements `dropping` drops: the elements the range names given up at once, and
    /// the replacements kept for the splice's drop. A range that panics drops the replacements,
    /// which the call owns.
    public func splice<Bounds: SliceBounds>(
        _ range: Bounds, _ replacements: [T], _ dropping: @escaping (T) throws(Panic) -> Void
    ) throws(Panic) -> Splice<T> {
        let positions: Swift.Range<Swift.Int>
        do throws(Panic) {
            positions = try range.positions(
                elements.count, at: StdLocations.current.collections.vecDrainRange)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                for replacement in replacements { try dropping(replacement) }
            }
            throw panic
        }
        let taken = Array(elements[positions])
        elements.removeSubrange(positions)
        return Splice(self, positions.lowerBound, taken, replacements).dropping(dropping)
    }
}

/// `vec::Splice` of elements with a destructor: the elements it took, given up one by one, and
/// the replacements its drop puts where they were, once it has dropped those it still holds. A
/// drop that panics there leaves the vector without them, and drops the rest, then the
/// replacements, as Rust's drain and replacements drop while the panic unwinds.
public final class Splice<Item>: Iter<Item> {
    let vector: Vec<Item>
    let start: Swift.Int
    let drained: Elements<Item>
    var replacements: [Item]?

    init(_ vector: Vec<Item>, _ start: Swift.Int, _ taken: [Item], _ replacements: [Item]) {
        self.vector = vector
        self.start = start
        drained = Elements(taken, .sequential)
        self.replacements = replacements
    }

    override public func next() throws(Panic) -> Item? { try drained.next() }
    override public func nextBack() throws(Panic) -> Item? { try drained.nextBack() }
    override public func sizeHint() throws(Panic) -> SizeHint { try drained.sizeHint() }

    override public func drop() throws(Panic) {
        guard let replacing = replacements else { return }
        replacements = nil
        drained.dropItem = dropItem
        do {
            try drained.drop()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                for replacement in replacing { try discard(replacement) }
            }
            throw panic
        }
        vector.elements.insert(contentsOf: replacing, at: start)
    }
}
