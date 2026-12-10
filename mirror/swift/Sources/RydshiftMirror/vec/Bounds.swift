/// Indexing by a position, which panics with Rust's message where the position is past the end.
public enum Bounds {
    @inlinable public static func checked(
        _ index: Swift.UInt, _ count: Swift.Int, at location: Location
    ) throws(Panic) -> Swift.Int {
        guard index < Swift.UInt(count) else {
            try outOfBounds(index, count, at: location)
        }
        return Swift.Int(index)
    }

    @usableFromInline @inline(never) static func outOfBounds(
        _ index: Swift.UInt, _ count: Swift.Int, at location: Location
    ) throws(Panic) -> Never {
        try Panics.raise(
            "index out of bounds: the len is \(count) but the index is \(index)",
            at: location)
    }
}
