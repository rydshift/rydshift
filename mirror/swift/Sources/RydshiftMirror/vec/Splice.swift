extension Vec {
    /// `splice`: the elements the range names given up as a drain gives them, and the
    /// replacements `replacing` makes of what the call is handed put in their place by the
    /// splice's drop. Its range is the drain's it makes, checked where that drain's is, before
    /// the replacements are made an iterator; a range that panics drops them as `unmade` does.
    public func splice<Bounds: SliceBounds>(
        _ range: Bounds, _ replacing: () throws(Panic) -> Iter<T>,
        unmade: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Splice<T> {
        let positions: Swift.Range<Swift.Int>
        do throws(Panic) {
            positions = try range.positions(
                elements.count, at: StdLocations.current.collections.vecDrainRange)
        } catch let panic {
            if let unmade { Panics.unwinding(panic) { () throws(Panic) in try unmade() } }
            throw panic
        }
        let taken = Array(elements[positions])
        elements.removeSubrange(positions)
        return Splice(self, positions.lowerBound, taken, try replacing())
    }
}

/// `vec::Splice`: the elements it took, given up one by one, and the replacements its drop puts
/// where they were once it has dropped those it still holds, as Rust's does: into the places the
/// drained elements left, then into as many more as the replacements' hint says are left, then
/// the rest gathered and placed at once; past the end, as `extend` puts them. A panic there
/// leaves what was placed, and drops the replacements as it unwinds.
public final class Splice<Item>: Iter<Item> {
    let vector: Vec<Item>
    /// Where the next replacement goes.
    var position: Swift.Int
    /// How many places before the elements after the range are free.
    var gap: Swift.Int
    let drained: Elements<Item>
    var replacements: Iter<Item>?

    init(_ vector: Vec<Item>, _ start: Swift.Int, _ taken: [Item], _ replacements: Iter<Item>) {
        self.vector = vector
        position = start
        gap = taken.count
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
        try replacing.owning { () throws(Panic) in
            try drained.drop()
            try place(replacing)
        }
        try replacing.drop()
    }

    /// `Splice::drop` once the drained elements are gone.
    func place(_ replacing: Iter<Item>) throws(Panic) {
        if position == vector.elements.count {
            try vector.extend(ByRef(replacing))
            return
        }
        guard try fill(replacing) else { return }
        let (lower, _) = try replacing.sizeHint()
        if lower > 0 {
            try moveTail(lower)
            guard try fill(replacing) else { return }
        }
        // What it gathers drops as the vector's elements do where a replacement panics.
        let gathering = ByRef(replacing)
        gathering.dropItem = dropItem
        let collected = try gathering.collectVec(vector.growth)
        if !collected.elements.isEmpty {
            try moveTail(Swift.UInt(collected.elements.count))
            vector.elements.insert(contentsOf: collected.elements, at: position)
        }
    }

    /// `Drain::fill`: replacements put into the free places, until they run out or the places do.
    func fill(_ replacing: Iter<Item>) throws(Panic) -> Swift.Bool {
        while gap > 0 {
            guard let item = try replacing.next() else { return false }
            vector.elements.insert(item, at: position)
            position += 1
            gap -= 1
        }
        return true
    }

    /// `Drain::move_tail`: room reserved for `additional` more before the elements after the
    /// range, as `RawVec::reserve` reserves it of the whole buffer they end.
    func moveTail(_ additional: Swift.UInt) throws(Panic) {
        vector.cap = try vector.growth.reserved(
            vector.cap, Swift.UInt(vector.elements.count), additional)
        gap = Swift.Int(additional)
    }
}
