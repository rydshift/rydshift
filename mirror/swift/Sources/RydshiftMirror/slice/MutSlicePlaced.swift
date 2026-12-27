// A mutable slice in a place both sides of a call reach, where the other side holds its elements
// otherwise: a view of the original's elements, each made `toward` the other's as it is read, and
// each write made back into the original's own slots as it ends.

extension MutSlice {
    /// The slice as the other side holds it: reads made `toward`, writes made `back` into this
    /// slice's own elements, which stay where they lie.
    public func crossed<Other>(
        _ toward: @escaping (Subject) -> Other, _ back: @escaping (Other) -> Subject
    ) -> MutSlice<Other> {
        let source = lent
        let lying = ViewedRun { [self] (index: Swift.Int, row: ElementRow) in elementPlace(start + index, row) }
        let place = MutRef<ArraySlice<Other>>(
            read: { ArraySlice(source.value.map(toward)) },
            write: { (written: ArraySlice<Other>) in source.value = ArraySlice(written.map(back)) },
            exchange: nil, placeAddress: nil, window: lying)
        return MutSlice<Other>(.slice(place), 0, count, placedRow)
    }
}

/// Where each element of a slice viewed as the other side holds it lies: where the one it views does.
final class ViewedRun {
    let lying: (Swift.Int, ElementRow) -> PlaceAddress?

    init(_ lying: @escaping (Swift.Int, ElementRow) -> PlaceAddress?) {
        self.lying = lying
    }
}
