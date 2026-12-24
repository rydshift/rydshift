// A buffer of the island's own it moves or lends to a program that reads addresses, a vector's, a
// boxed slice's or a boxed `str`'s, lies where the island has it, as Rust's moves with its value: a
// vector's elements lie there until they outgrow its capacity, as Rust's move when the buffer
// grows, and a box's for as long as it lives. A string's text lies there through
// `IslandLentTextPlaces`, with room for its capacity.

/// What a box may hold that the island lent or moved at an address of its own.
protocol IslandLyingBuffer {
    /// Where the island has its first element or byte, where it is the island's own it placed.
    var islandAddress: Swift.UInt? { get }
}

extension ArraySlice: IslandLyingBuffer {
    var islandAddress: Swift.UInt? { IslandLentRunPlaces.lying(self)?.place.address }
}

extension Str: IslandLyingBuffer {
    var islandAddress: Swift.UInt? { IslandLentTextPlaces.islandAddress(self) }
}

extension Vec {
    /// Its buffer lies at `at` in the island, room for `cap` elements laid out in `row`s, until its
    /// elements outgrow it. A buffer of no bytes lies at the alignment of an element, as Rust's
    /// dangling one does, wherever the island says.
    func lies(atIsland at: Swift.UInt, _ row: ElementRow, cap: Swift.UInt) {
        let (bytes, overflow) = cap.multipliedReportingOverflow(by: row.size)
        guard !overflow, let spanned = Swift.Int(exactly: bytes) else {
            fatalError("rydshift: the island's answer has a vector larger than memory")
        }
        guard spanned > 0 else { return }
        elementsLying.lying = PlaceAddress(IslandLentRunPlaces.lent, dangling: at)
        elementsLying.spanned = spanned
    }
}

extension IslandCodecs {
    /// `value` boxed, the box lying where the island has what it holds where that is the island's
    /// own it placed. A program that reads no address placed nothing, and asks no more.
    static func boxed<Inner>(_ value: Inner) -> Box<Inner> {
        let boxed = Box(value)
        guard IslandLentRunPlaces.anyPlaced || IslandLentTextPlaces.anyPlaced else { return boxed }
        if let lying = (value as? any IslandLyingBuffer)?.islandAddress {
            boxed.dangling = lying
        }
        return boxed
    }
}
