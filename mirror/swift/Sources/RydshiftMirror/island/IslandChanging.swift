/// What a call lends an island to change inside another value, each behind a mutable reference: it
/// is written as what it refers to, and what the island leaves of it is read back into the place
/// the reference names after the call.
public struct IslandChanges {
    let recorded: [(inout IslandReader) throws(Panic) -> Void]

    /// Reads back what a parameter lent to change, last written first: what borrows another was
    /// read after it.
    public func read(_ reader: inout IslandReader) throws(Panic) {
        for change in recorded.reversed() { try change(&reader) }
    }
}

extension IslandCodecs {
    /// `value` of what a reference refers to, read back by what `back` does with it.
    static func lentToChange<Lent, Held>(
        _ value: IslandCodec<Held>, held: @escaping (Lent) -> Held, back: @escaping (Lent, Held) -> Void,
        made: @escaping (Held) -> Lent, live: ((Lent) -> Any)? = nil, parts: IslandParts? = nil
    ) -> IslandCodec<Lent> {
        IslandCodec(
            encode: { (lent: Lent, writer: inout IslandWriter) throws(Panic) in
                try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                    try value.encode(held(lent), &writer)
                }
                writer.change { (reader: inout IslandReader) throws(Panic) in
                    back(lent, try value.decode(&reader))
                }
                // Where a reference the function gives back into it is found.
                writer.record(IslandPlace(
                    read: { live?(lent) ?? held(lent) },
                    write: { (left: Any) in if let left = left as? Held { back(lent, left) } },
                    parts: parts ?? value.parts))
            },
            decode: { (_: inout IslandReader) throws(Panic) -> Lent in
                fatalError("rydshift: the island gave the bytes of a mutable reference")
            })
    }

    /// A reference that holds the place of a value.
    public static func changing<Held>(_ value: IslandCodec<Held>) -> IslandCodec<MutRef<Held>> {
        lentToChange(
            value, held: { (lent: MutRef<Held>) -> Held in lent.value },
            back: { (lent: MutRef<Held>, left: Held) in lent.value = left })
    }

    /// A reference that is the object it refers to, which `replace` makes take what comes back.
    public static func changingObject<Held: AnyObject>(
        _ value: IslandCodec<Held>, _ replace: @escaping (Held, Held) -> Void
    ) -> IslandCodec<Held> {
        lentToChange(value, held: { (lent: Held) -> Held in lent }, back: replace)
    }

    /// `&mut [T]`, whose elements are changed where they are.
    public static func changingSlice<Element>(
        _ value: IslandCodec<ArraySlice<Element>>
    ) -> IslandCodec<MutSlice<Element>> {
        lentToChange(
            value, held: { (lent: MutSlice<Element>) -> ArraySlice<Element> in lent.shared },
            back: { (lent: MutSlice<Element>, left: ArraySlice<Element>) in
                for (position, element) in left.enumerated() { lent[position] = element }
            })
    }

    /// A reference to a value that stays in the island, which is changed where it is: its handle
    /// is all that crosses.
    public static func changingHandle<Held>(_ value: IslandCodec<Held>) -> IslandCodec<MutRef<Held>> {
        IslandCodec(
            encode: { (lent: MutRef<Held>, writer: inout IslandWriter) throws(Panic) in
                try value.encode(lent.value, &writer)
            },
            decode: { (_: inout IslandReader) throws(Panic) -> MutRef<Held> in
                fatalError("rydshift: the island gave the bytes of a mutable reference")
            })
    }
}
