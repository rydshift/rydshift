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
        let number = homeNamed(entries, &writer)
        awaited(entries, number, back)
        return number
    }

    /// The number the value about to be written to `writer` is named by, whose changes go home.
    public static func homeNamed(_ entries: IslandEntries, _ writer: inout IslandWriter) -> UInt64 {
        let number = IslandCells.of(entries).number()
        writer.number(number)
        return number
    }

    /// Has `changes`, what the value named `number` lent to change, read back when it goes home.
    public static func changesGoHome(
        _ entries: IslandEntries, _ number: UInt64, _ changes: IslandChanges
    ) {
        awaited(entries, number) { (reader: inout IslandReader) throws(Panic) in
            try changes.read(&reader)
        }
    }

    /// Has `back` read what the value named `number` left when it goes home.
    private static func awaited(
        _ entries: IslandEntries, _ number: UInt64,
        _ back: @escaping (inout IslandReader) throws(Panic) -> Void
    ) {
        let going = IslandGoingHome(back)
        IslandCells.of(entries).lend(going, going, number)
    }
}
