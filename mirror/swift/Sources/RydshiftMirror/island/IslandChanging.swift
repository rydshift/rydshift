import Synchronization

/// What a call lends an island to change inside another value, each behind a mutable reference: it
/// is written as what it refers to, and what the island leaves of it is read back into the place
/// the reference names after the call. One a cell holds crosses as its place instead: its number,
/// whether the program waits for it among the news, then what is there. The island writes it back
/// with the number as the cell's value comes back, or among the news where the cell moved
/// (`cells/referred.rs` of the codec).
public struct IslandChanges {
    let recorded: [(inout IslandReader) throws(Panic) -> Void]

    /// Reads back what a parameter lent to change, last written first: what borrows another was
    /// read after it.
    public func read(_ reader: inout IslandReader) throws(Panic) {
        for change in recorded.reversed() { try change(&reader) }
    }
}

/// A place a cell's mutable reference refers to, and what puts a value there.
private final class IslandHeldPlace<Lent, Held>: @unchecked Sendable {
    // Shared across threads safely: both are set as it is made, and only read from then on.
    let lent: Lent
    let back: (Lent, Held) -> Void

    init(_ lent: Lent, _ back: @escaping (Lent, Held) -> Void) {
        self.lent = lent
        self.back = back
    }
}

/// The numbers of the island's places have this bit set.
private let islandPlace: UInt64 = 1 << 63

/// Each place a cell's mutable reference refers to, by its number, which is one of the cells'.
private let heldPlaces = Synchronization.Mutex<[UInt64: any AnyObject & Sendable]>([:])

extension IslandCodecs {
    /// `value` as the value of a cell of `entries` crosses, where the cell moves or not: a mutable
    /// reference within it crosses as the place it refers to.
    static func celled<Value>(
        _ entries: IslandEntries, _ value: IslandCodec<Value>, moving: Swift.Bool
    ) -> IslandCodec<Value> {
        IslandCodec(
            encode: { (written: Value, writer: inout IslandWriter) throws(Panic) in
                let outer = writer.cell
                writer.cell = (entries, moving)
                defer { writer.cell = outer }
                try value.encode(written, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Value in
                let outer = reader.cell
                reader.cell = entries
                defer { reader.cell = outer }
                return try value.decode(&reader)
            },
            parts: value.parts, letGo: value.letGo)
    }

    /// Writes the number of the place `lent` refers to, which `back` puts a value in, and whether
    /// the program waits for it among the news: where the cell moves, as the call is over.
    private static func numbered<Lent, Held>(
        _ lent: Lent, _ value: IslandCodec<Held>, _ back: @escaping (Lent, Held) -> Void,
        _ entries: IslandEntries, moving: Swift.Bool, _ writer: inout IslandWriter
    ) {
        let number: UInt64
        if moving {
            number = Island.goesHome(entries, &writer) { (reader: inout IslandReader) throws(Panic) in
                let outer = reader.cell
                reader.cell = entries
                defer { reader.cell = outer }
                back(lent, try value.decode(&reader))
            }
        } else {
            number = IslandCells.of(entries).number()
            writer.number(number)
        }
        heldPlaces.withLock { (places: inout [UInt64: any AnyObject & Sendable]) in
            places[number] = IslandHeldPlace(lent, back)
        }
        writer.number(UInt8(moving ? 1 : 0))
    }

    /// `value` of what a reference refers to, read back by what `back` does with it; `made` makes
    /// one of a place of the island's that a cell holds.
    static func lentToChange<Lent, Held>(
        _ value: IslandCodec<Held>, held: @escaping (Lent) -> Held, back: @escaping (Lent, Held) -> Void,
        made: @escaping (Held) -> Lent, live: ((Lent) -> Any)? = nil, parts: IslandParts? = nil
    ) -> IslandCodec<Lent> {
        IslandCodec(
            encode: { (lent: Lent, writer: inout IslandWriter) throws(Panic) in
                if let cell = writer.cell {
                    numbered(lent, value, back, cell.entries, moving: cell.moving, &writer)
                    return try value.encode(held(lent), &writer)
                }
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
            decode: { (reader: inout IslandReader) throws(Panic) -> Lent in
                guard reader.cell != nil else {
                    fatalError("rydshift: the island gave the bytes of a mutable reference")
                }
                let number = try reader.number(UInt64.self)
                guard try reader.number(UInt8.self) == 0 else {
                    fatalError("rydshift: an island wrote a place of a cell as one the program waits for")
                }
                let left = try value.decode(&reader)
                let known = heldPlaces.withLock { (places: inout [UInt64: any AnyObject & Sendable]) in places[number] }
                if let known = known as? IslandHeldPlace<Lent, Held> {
                    known.back(known.lent, left)
                    return known.lent
                }
                guard number & islandPlace != 0 else {
                    fatalError("rydshift: an island wrote a place of the program it was never lent")
                }
                // A place of the island's, which goes back there by its number.
                let fresh = made(left)
                heldPlaces.withLock { (places: inout [UInt64: any AnyObject & Sendable]) in
                    places[number] = IslandHeldPlace(fresh, back)
                }
                return fresh
            })
    }

    /// A reference that holds the place of a value.
    public static func changing<Held>(_ value: IslandCodec<Held>) -> IslandCodec<MutRef<Held>> {
        lentToChange(
            value, held: { (lent: MutRef<Held>) -> Held in lent.value },
            back: { (lent: MutRef<Held>, left: Held) in lent.value = left },
            made: { (left: Held) in MutRef(holding: left) })
    }

    /// A reference that is the object it refers to, which `replace` makes take what comes back.
    public static func changingObject<Held: AnyObject>(
        _ value: IslandCodec<Held>, _ replace: @escaping (Held, Held) -> Void
    ) -> IslandCodec<Held> {
        lentToChange(value, held: { (lent: Held) -> Held in lent }, back: replace, made: { (left: Held) in left })
    }

    /// `&mut [T]`, whose elements are changed where they are.
    public static func changingSlice<Element>(
        _ value: IslandCodec<ArraySlice<Element>>
    ) -> IslandCodec<MutSlice<Element>> {
        lentToChange(
            value, held: { (lent: MutSlice<Element>) -> ArraySlice<Element> in lent.shared },
            back: { (lent: MutSlice<Element>, left: ArraySlice<Element>) in
                for (position, element) in left.enumerated() { lent[position] = element }
            },
            made: { (left: ArraySlice<Element>) in MutSlice(slice: MutRef(holding: left)) },
            live: { (lent: MutSlice<Element>) -> Any in lent })
    }

    /// A reference to a value that stays in the island, which is changed where it is: its handle
    /// is all that crosses, and in a cell the place that holds it, which takes the handle back.
    public static func changingHandle<Held>(_ value: IslandCodec<Held>) -> IslandCodec<MutRef<Held>> {
        let placed = changing(value)
        return IslandCodec(
            encode: { (lent: MutRef<Held>, writer: inout IslandWriter) throws(Panic) in
                if writer.cell != nil { return try placed.encode(lent, &writer) }
                try value.encode(lent.value, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> MutRef<Held> in
                guard reader.cell != nil else {
                    fatalError("rydshift: the island gave the bytes of a mutable reference")
                }
                return try placed.decode(&reader)
            })
    }
}
