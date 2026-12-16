/// A value the program lends an island to change, which the values the call gives may borrow: the
/// island keeps it until the last of them is gone, and sends what it holds then home among the news
/// of its cells, under the number the program wrote before it (`kept.rs` of the island's codec).
/// The program cannot reach the value before then, as Rust's borrow of it lasts as long.
final class IslandGoingHome: NumberedCell {
    private let back: (inout IslandReader) throws(Panic) -> Void

    init(_ back: @escaping (inout IslandReader) throws(Panic) -> Void) {
        self.back = back
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        try back(&reader)
    }
}

extension Island {
    /// Names the value about to be written to `writer`, whose changes `back` reads when they go
    /// home: the cells hold it until then. The number it is named by.
    @discardableResult
    public static func goesHome(
        _ entries: IslandEntries, _ writer: inout IslandWriter,
        _ back: @escaping (inout IslandReader) throws(Panic) -> Void
    ) -> UInt64 {
        let cells = IslandCells.of(entries)
        let number = cells.number()
        writer.number(number)
        let going = IslandGoingHome(back)
        cells.lend(going, going, number)
        return number
    }
}
