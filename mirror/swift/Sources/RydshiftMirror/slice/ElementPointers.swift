// `as_ptr` and `as_mut_ptr` of a slice or a vector of values Swift holds by value: the place of
// the first element, which a pointer to it is. Where there is none, the pointer is one nothing
// reads or writes through, which Rust leaves undefined.

extension RawPointers {
    /// `as_ptr` of a shared slice: its first element, which nothing writes while it is lent.
    public static func elementsPointer<Element>(_ slice: ArraySlice<Element>) -> MutRef<Element> {
        guard let first = slice.first else { return pastElements() }
        return MutRef(get: { first }, set: { (_: Element) in writtenShared() })
    }

    /// `as_mut_ptr` of a mutable slice: the place of its first element.
    public static func elementsPointer<Element>(_ slice: MutSlice<Element>) -> MutRef<Element> {
        slice.count > 0 ? slice.place(0) : pastElements()
    }

    /// `as_ptr` and `as_mut_ptr` of a vector: the place of its first element.
    public static func elementsPointer<Element>(_ vector: Vec<Element>) -> MutRef<Element> {
        vector.isEmpty ? pastElements() : vector.place(0)
    }

    /// The pointer at where the first element of a slice that has none would lie.
    static func pastElements<Element>() -> MutRef<Element> {
        MutRef(get: { readPastElements() }, set: { (_: Element) in readPastElements() })
    }

    static func readPastElements() -> Never {
        fatalError("rydshift: a read or a write through the pointer at the elements of an empty slice, whose behavior Rust does not define")
    }

    static func writtenShared() -> Never {
        fatalError("rydshift: a write through a pointer made of a shared slice, whose behavior Rust does not define")
    }
}
