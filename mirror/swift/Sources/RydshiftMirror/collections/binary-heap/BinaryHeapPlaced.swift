// A binary heap in a place both sides of a call reach, where the other side holds its elements
// otherwise: a heap over a view of the original's vector, which every change of a heap goes
// through, so each is the original's as it ends (`Placing.swift`).

extension BinaryHeap {
    /// The heap as the other side of a call holds it, where both reach it as one place: a heap of a
    /// view of this one's vector (`Vec.placed`), comparing what it holds made back by `back` as
    /// this heap compares, which crossed back is this heap.
    public func placed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> BinaryHeap<Other> {
        if let source = source as? BinaryHeap<Other> { return source }
        let (le, ge, lt) = (le, ge, lt)
        let made = BinaryHeap<Other>(
            data.placed(toward, back),
            { (value: Other, other: Other, location: Location) throws(Panic) in try le(back(value), back(other), location) },
            { (value: Other, other: Other, location: Location) throws(Panic) in try ge(back(value), back(other), location) },
            { (value: Other, other: Other, location: Location) throws(Panic) in try lt(back(value), back(other), location) })
        made.source = self
        return made
    }
}
