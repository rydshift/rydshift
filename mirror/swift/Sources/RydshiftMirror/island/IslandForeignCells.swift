/// A cell whose value is in one crate's island, which the program lends another crate's island
/// while it is there. Every crate's island is in the program's address space, so the other reaches
/// the cell where the first keeps it: the program asks the first where that is, and writes the
/// cell as its address and the values it is the first cell of there (`cells/foreign.rs` of the
/// island's codec). Nothing of it is the second island's to send home.

/// What follows a cell's number where another crate's island has it.
private let foreignCell: UInt8 = 2

/// A cell with a number in one crate's island, which may be lent to another's.
protocol ElsewhereLinked: AnyObject {
    /// Whether the value is in an island of a crate other than `cells`' now.
    func elsewhere(_ cells: IslandCells) -> Swift.Bool
    /// Where the island that has it keeps it, and the values it is the first cell of there, by the
    /// bits of their types' identities: nil where it is not where it stays yet.
    func located() -> (at: UInt64, holders: [(low: UInt64, high: UInt64, at: UInt64)])?
}

extension LinkedSubject: ElsewhereLinked {
    func elsewhere(_ cells: IslandCells) -> Swift.Bool {
        self.cells !== cells && homing.locked({ live })
            && self.cells.entries.key.description != cells.entries.key.description
    }

    func located() -> (at: UInt64, holders: [(low: UInt64, high: UInt64, at: UInt64)])? {
        let answer = cells.acted(number, .located, { (_: inout IslandWriter) in }) {
            (reader: inout IslandReader) throws(Panic) -> (UInt64, [(low: UInt64, high: UInt64, at: UInt64)]) in
            let at = try reader.number(UInt64.self)
            let count = try reader.number(UInt32.self)
            var holders: [(low: UInt64, high: UInt64, at: UInt64)] = []
            for _ in 0..<count {
                let low = try reader.number(UInt64.self)
                let high = try reader.number(UInt64.self)
                holders.append((low, high, try reader.number(UInt64.self)))
            }
            return (at, holders)
        }
        guard let answer, answer.0 != 0 else { return nil }
        return answer
    }
}

extension IslandCodecs {
    /// Writes `linked`'s cell as one another crate's island has, where it is: true where it is,
    /// and it was written so.
    static func lentElsewhere(_ writer: inout IslandWriter, _ linked: AnyObject?, _ cells: IslandCells) -> Swift.Bool {
        guard !isMoving(writer), let linked = linked as? ElsewhereLinked, linked.elsewhere(cells) else {
            return false
        }
        if writer.handing {
            fatalError("rydshift: a cell another crate's island holds was handed over to this one's")
        }
        guard let place = linked.located() else {
            fatalError("rydshift: a cell another crate's island holds was lent to this one's before it was where it stays")
        }
        writer.parts += 1
        writer.number(cells.number())
        writer.number(foreignCell)
        writer.number(place.at)
        writer.number(UInt32(clamping: place.holders.count))
        for holder in place.holders {
            writer.number(holder.low)
            writer.number(holder.high)
            writer.number(holder.at)
        }
        return true
    }

    /// Writes what a `RefCell` lent holds: the value where no borrow prevents it, as it is while
    /// one is read.
    static func lent<Subject>(
        _ writer: inout IslandWriter, _ cell: RefCell<Subject>, _ value: IslandCodec<Subject>
    ) throws(Panic) {
        writer.number(Int32(clamping: cell.borrows))
        if cell.borrows < 0 { return }
        if cell.borrows == 0 {
            return try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                try value.encode(cell.value, &writer)
            }
        }
        let lending = writer.lending
        writer.lending = max(lending, 1)
        try value.encode(cell.value, &writer)
        writer.lending = lending
    }
}
