// A mutable slice in a place both sides of a call reach, where the other side holds its elements
// otherwise: a view of the original's elements, each made `toward` the other's as it is read, and
// each write made back into the original's own slots as it ends.

extension MutSlice {
    /// The slice as the other side holds it: reads made `toward`, writes made `back` into this
    /// slice's own elements, which stay where they lie.
    public func placed<Other>(
        _ toward: @escaping (Subject) -> Other, _ back: @escaping (Other) -> Subject
    ) -> MutSlice<Other> {
        let source = lent
        return MutSlice<Other>(slice: MutRef(
            get: { ArraySlice(source.value.map(toward)) },
            set: { (written: ArraySlice<Other>) in source.value = ArraySlice(written.map(back)) }))
    }
}
