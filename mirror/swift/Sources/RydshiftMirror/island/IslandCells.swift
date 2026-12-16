// A `Cell` or a `RefCell` lent to an island, or inside an allocation it shares with the program, is
// one cell whose value is in the island (`wire/cells.rs` of the island's codec). The program's own
// cell names it by a number, and asks the island for each read and write while it is linked: a
// `Cell` through its place, and a `RefCell` as it is borrowed. What a lent cell holds comes back
// among the news an island leaves, which are read after each call. A cell stays on its thread, and
// so do its number and the island's half of it.
//
// A `RefCell` lent while the program borrows it lends what it holds as it is, its cells by numbers
// of their own, until the last of those borrows is over: the value is the island's cell's then.

/// What the program asks of a cell, as the island's support numbers it.
enum IslandCellAct: UInt8 {
    case get = 0
    case set = 1
    case leave = 2
    case borrow = 3
    case retain = 4
    case release = 5
    case take = 6
    case put = 7
    case keep = 8
    case exchange = 9
    case lock = 10
    case read = 11
    case poisoned = 12
    case clearPoison = 13
    case loan = 14
    case unloan = 15
    /// Where the cell is, for another crate's island it is lent to while it is in this one's.
    case located = 16
}

/// The number of the next cell the program lends, of any thread's: the island reaches an atomic
/// or a lock by its number from every thread. 0 is one that moves.
private let nextCellNumber = Atomic<UInt64>(1)

/// A cell of the program's with a number, whether or not its value is in the island now.
protocol NumberedCell: AnyObject {
    /// Takes back what the cell holds, read of the news.
    func home(_ reader: inout IslandReader) throws(Panic)
}

/// A `RefCell` in an island whose value the program has for as long as it borrows it.
protocol BorrowedCell: AnyObject {
    /// The link of the shared allocation it is in, if any.
    var within: UInt64? { get }
    /// Gives the island the value of a cell the program leaked its borrow of.
    func leave()
}

/// The cells one island's crate reaches by number on one thread.
final class IslandCells {
    /// A cell's number, held as long as the cell is.
    private struct Numbered {
        weak var cell: (any NumberedCell)?
    }

    let entries: IslandEntries
    private var numbered: [UInt64: Numbered] = [:]
    /// How many numbers there may be before those of cells that are gone are let go of.
    private var kept = 64
    /// The lent cells that have not come home, each with what its number names, which another
    /// thread whose loan of one ends last sends home (`IslandLoans.swift`).
    private var lent: [UInt64: (numbered: any NumberedCell, cell: AnyObject)] = [:]
    private let lending = Monitor()
    /// The loans of cells other calls lent that calls of this thread took, by how deep in calls
    /// into islands each was taken.
    var loans: [(depth: Swift.Int, end: () -> Void)] = []

    /// The cells whose values the program has for as long as it borrows them, by number.
    var borrowed: [UInt64: any BorrowedCell] = [:]

    init(_ entries: IslandEntries) {
        self.entries = entries
    }

    static func of(_ entries: IslandEntries) -> IslandCells {
        let state = ThreadState.current
        let key = entries.key.description
        if let cells = state.islandCells[key] { return cells }
        let made = IslandCells(entries)
        state.islandCells[key] = made
        return made
    }

    /// Gives the island the value of each cell in the allocation `link` names that the program
    /// leaked a borrow of, which it does once it has no reference to the allocation.
    static func abandon(_ entries: IslandEntries, _ link: UInt64) {
        let state = ThreadState.current
        guard !state.islandCells.isEmpty,
            let cells = state.islandCells[entries.key.description]
        else { return }
        for borrowed in cells.borrowed.values where borrowed.within == link { borrowed.leave() }
    }

    /// Gives back the loans the call that ended took, and reads what each island sent home of the
    /// cells it was lent on this thread.
    static func settle() {
        let state = ThreadState.current
        let islands = state.islandCells
        guard !islands.isEmpty else { return }
        for cells in islands.values {
            cells.unloan(from: state.callingIsland)
            cells.settled()
        }
    }

    /// Reads the news: each cell that came home, and what it holds.
    func settled() {
        guard !lending.locked({ lent.isEmpty }) else { return }
        answered { () throws(Panic) in
            var reader = try Island.asked(entries, Island.begin()) { entries.cellNews() }
            while reader.at < reader.bytes.count {
                let number = try reader.number(UInt64.self)
                guard let home = lending.locked({ lent.removeValue(forKey: number) }) else {
                    fatalError("rydshift: an island sent home a cell the program never lent it")
                }
                try home.numbered.home(&reader)
            }
        }
    }

    func named(_ number: UInt64) -> (any NumberedCell)? { numbered[number]?.cell }

    func name(_ cell: any NumberedCell, _ number: UInt64) {
        if numbered.count >= kept {
            numbered = numbered.filter { $0.value.cell != nil }
            kept = max(64, numbered.count * 2)
        }
        numbered[number] = Numbered(cell: cell)
    }

    func number() -> UInt64 {
        nextCellNumber.wrappingAdd(1, ordering: .relaxed).oldValue
    }

    func lend(_ numbered: any NumberedCell, _ cell: AnyObject, _ number: UInt64) {
        lending.locked { lent[number] = (numbered, cell) }
    }

    /// Lets go of the number of a cell another thread's call sent home.
    func unlend(_ number: UInt64) {
        lending.locked { lent[number] = nil }
    }

    /// Lets go of the number of a cell in a value that is the island's from now on.
    func hand(_ number: UInt64) {
        (borrowed[number])?.leave()
        unlend(number)
    }

    /// Asks the island `act` of a cell, with what `write` writes, and reads its answer by `read`:
    /// none where the loan ended within the call that is running, and the value came home.
    func acted<Answer>(
        _ number: UInt64, _ act: IslandCellAct, _ write: (inout IslandWriter) throws(Panic) -> Void,
        _ read: (inout IslandReader) throws(Panic) -> Answer
    ) -> Answer? {
        answered { () throws(Panic) -> Answer? in
            var writer = Island.begin()
            writer.number(number)
            writer.number(act.rawValue)
            try write(&writer)
            var reader = try Island.asked(entries, writer) { entries.cellAct() }
            guard try reader.tag(of: "whether a cell is lent") else {
                settled()
                return nil
            }
            let answer = try read(&reader)
            try reader.finish()
            return answer
        }
    }

    /// `body`, which runs no code of the program's that panics.
    func answered<Answer>(_ body: () throws(Panic) -> Answer) -> Answer {
        do {
            return try body()
        } catch {
            fatalError("rydshift: the island panicked reaching a cell, which runs no code that panics")
        }
    }
}

/// What every kind of cell is to an island.
class LinkedSubject<Subject> {
    /// The cells of the thread that lent it, whose call sends it home (`IslandLoans.swift`).
    var cells: IslandCells
    let number: UInt64
    let value: IslandCodec<Subject>
    /// Whether the value is in the island now.
    var live = false
    /// Whether another thread may reach it, which lends it again by a loan of it; and that thread
    /// lent it.
    let shared: Swift.Bool
    var lender = Threads.current().id
    /// What a thread that finds it gone waits on until it is home.
    let homing = Monitor()

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Subject>, shared: Swift.Bool = false) {
        self.cells = cells
        self.number = number
        self.value = value
        self.shared = shared
    }

    func act(_ act: IslandCellAct) {
        _ = cells.acted(
            number, act, { (_: inout IslandWriter) in }, { (_: inout IslandReader) in })
    }

    func put(_ act: IslandCellAct, _ held: Subject) -> Swift.Bool {
        let value = self.value
        let written: Void? = cells.acted(
            number, act,
            { (writer: inout IslandWriter) throws(Panic) in try value.encode(held, &writer) },
            { (_: inout IslandReader) in })
        return written != nil
    }

    /// Whether the value is in an island of other than `cells`: a cell is in one at a time.
    fileprivate func usable(_ cells: IslandCells) -> Swift.Bool {
        if self.cells === cells { return true }
        guard homing.locked({ live }) else { return false }
        if shared, self.cells.entries.key.description == cells.entries.key.description { return true }
        fatalError("rydshift: a cell that is not `Sync` crossed on a thread other than the one whose island has it")
    }
}

/// A `Cell` with a number.
final class LinkedCell<Subject>: LinkedSubject<Subject>, NumberedCell {
    private weak var cell: Cell<Subject>?
    /// Where the cell reads what it holds while it is linked to none.
    private var own: MutRef<Subject>?

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Subject>, _ cell: Cell<Subject>) {
        self.cell = cell
        super.init(cells, number, value)
        cells.name(self, number)
        cell.linked = self
    }

    var named: Cell<Subject>? { cell }

    /// Has the cell ask the island for its value.
    func link() {
        guard let cell else { return }
        live = true
        own = cell.place
        cell.place = MutRef(
            get: { [self, unowned cell] in
                let value = self.value
                let read = cells.acted(
                    number, .get, { (_: inout IslandWriter) in },
                    { (reader: inout IslandReader) throws(Panic) in try value.decode(&reader) })
                return read ?? cell.value
            },
            set: { [self, unowned cell] (element: Subject) in
                if !put(.set, element) { cell.value = element }
            })
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        live = false
        let held = try value.decode(&reader)
        guard let cell else { return }
        cell.place = own
        own = nil
        cell.value = held
    }
}

/// A `RefCell` with a number.
final class LinkedRefCell<Subject>: LinkedSubject<Subject>, NumberedCell, BorrowLink, BorrowedCell {
    private weak var cell: RefCell<Subject>?
    var within: UInt64?
    /// Whether the value was lent as it is, and is the program's until its last borrow is over.
    private var lends = false

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Subject>, _ cell: RefCell<Subject>) {
        self.cell = cell
        super.init(cells, number, value)
        cells.name(self, number)
        cell.linked = self
    }

    var named: RefCell<Subject>? { cell }

    func link() {
        live = true
        guard let cell else { return }
        cell.flag.link = self
        lends = cell.borrows > 0
        if cell.borrows != 0 { cells.borrowed[number] = self }
    }

    func borrowed() -> Swift.Bool {
        // What a shared borrow of the program's reads is what every other reads while it lasts.
        if let cell, cell.borrows > 0 {
            act(.retain)
            return true
        }
        return begun(.borrow) ?? ((cell?.borrows ?? 0) >= 0)
    }

    func taken() -> Swift.Bool {
        guard let taken = begun(.take) else { return cell?.borrows == 0 }
        if taken { cells.borrowed[number] = self }
        return taken
    }

    /// Begins a borrow with the value as the island has it: false where one it made prevents it,
    /// and none where the cell came home.
    private func begun(_ act: IslandCellAct) -> Swift.Bool? {
        let value = self.value
        let cell = self.cell
        return cells.acted(number, act, { (_: inout IslandWriter) in }) {
            (reader: inout IslandReader) throws(Panic) -> Swift.Bool in
            guard try reader.tag(of: "whether a cell was borrowed") else { return false }
            let held =
                act == .borrow
                ? try reader.shown { (reader: inout IslandReader) throws(Panic) in try value.decode(&reader) }
                : try value.decode(&reader)
            cell?.value = held
            return true
        }
    }

    func released() {
        act(.release)
        if live, lends, cell?.borrows == 0 { keep() }
    }

    func put() {
        cells.borrowed[number] = nil
        if let cell { _ = put(.put, cell.value) }
    }

    /// Gives the island the value it was lent.
    private func keep() {
        lends = false
        cells.borrowed[number] = nil
        guard let cell else { return }
        cells.answered { () throws(Panic) in
            var writer = Island.begin()
            writer.handing = true
            try value.encode(cell.value, &writer)
        }
        act(.keep)
    }

    func leave() {
        if lends { return keep() }
        cells.borrowed[number] = nil
        if let cell { _ = put(.leave, cell.value) }
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        live = false
        lends = false
        cells.borrowed[number] = nil
        let state = try reader.number(Int8.self)
        let held = try reader.tag(of: "whether a cell holds its value")
            ? try value.decode(&reader) : nil
        guard let cell else { return }
        cell.flag.link = nil
        cell.borrow(as: state)
        // A mutable borrow the program still holds has the value already.
        if let held { cell.value = held }
    }
}

extension RefCell {
    /// Borrows the cell as an island left it: by a guard it never dropped.
    fileprivate func borrow(as state: Int8) {
        if state > 0 { borrows += 1 }
        if state < 0 { borrows = -1 }
    }
}

extension IslandCodecs {
    /// Writes the number of a cell the island then shares with the program, whether that is new to
    /// the island, and what the cell holds where it is.
    static func share<Subject>(
        _ writer: inout IslandWriter, _ linked: LinkedSubject<Subject>, _ numbered: any NumberedCell,
        _ cell: AnyObject, _ link: () -> Void,
        _ hold: (inout IslandWriter) throws(Panic) -> Void
    ) throws(Panic) {
        if writer.handing {
            if linked.live { linked.cells.hand(linked.number) }
            linked.live = false
            return
        }
        writer.parts += 1
        let current = IslandCells.of(linked.cells.entries)
        // A loan may have ended since the call that is running began.
        if linked.live && !writer.settled && linked.cells === current { linked.cells.settled() }
        writer.settled = true
        if linked.live && linked.shared { linked.loaned(numbered, current) }
        writer.number(linked.number)
        writer.bool(!linked.live)
        if linked.live { return }
        linked.cells = current
        linked.lender = Threads.current().id
        try hold(&writer)
        // One in a shared allocation stays linked for as long as the allocation does.
        if writer.sharing == nil { linked.cells.lend(numbered, cell, linked.number) }
        link()
    }

    /// Writes what a `RefCell` lent holds: the value where no borrow prevents it, as it is while
    /// one is read.
    private static func lent<Subject>(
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

    /// Whether a cell being written moves with what holds it.
    static func isMoving(_ writer: IslandWriter) -> Swift.Bool {
        writer.lending == 0 && writer.sharing == nil && !writer.handing
    }

    /// `Cell<T>`, whose value crosses by `value`.
    public static func cell<Subject>(_ entries: IslandEntries, _ plain: IslandCodec<Subject>) -> IslandCodec<Cell<Subject>> {
        let value = celled(entries, plain, moving: false)
        let movingValue = celled(entries, plain, moving: true)
        return IslandCodec(
            encode: { (held: Cell<Subject>, writer: inout IslandWriter) throws(Panic) in
                if isMoving(writer) {
                    writer.number(UInt64(0))
                    return try movingValue.encode(held.value, &writer)
                }
                let cells = IslandCells.of(entries)
                let linked = held.linked.flatMap { $0.usable(cells) ? $0 : nil }
                    ?? LinkedCell(cells, cells.number(), value, held)
                try share(&writer, linked, linked, held, linked.link) {
                    (writer: inout IslandWriter) throws(Panic) in
                    try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                        try value.encode(held.value, &writer)
                    }
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Cell<Subject> in
                let number = try reader.number(UInt64.self)
                if number == 0 { return Cell(try value.decode(&reader)) }
                reader.parts += 1
                let cells = IslandCells.of(entries)
                if let known = cells.named(number) as? LinkedCell<Subject>, let cell = known.named { return cell }
                // The value is the island's to give, as the cell is read.
                let made = Cell<Subject>(unread: ())
                LinkedCell(cells, number, value, made).link()
                return made
            })
    }

    /// `RefCell<T>`, whose value crosses by `value`.
    public static func refCell<Subject>(
        _ entries: IslandEntries, _ plain: IslandCodec<Subject>
    ) -> IslandCodec<RefCell<Subject>> {
        let value = celled(entries, plain, moving: false)
        let movingValue = celled(entries, plain, moving: true)
        return IslandCodec(
            encode: { (held: RefCell<Subject>, writer: inout IslandWriter) throws(Panic) in
                if isMoving(writer) {
                    writer.number(UInt64(0))
                    writer.number(Int8(held.borrows.signum()))
                    return try movingValue.encode(held.value, &writer)
                }
                let cells = IslandCells.of(entries)
                let linked = held.linked.flatMap { $0.usable(cells) ? $0 : nil }
                    ?? LinkedRefCell(cells, cells.number(), value, held)
                if !writer.handing { linked.within = writer.sharing }
                try share(&writer, linked, linked, held, linked.link) {
                    (writer: inout IslandWriter) throws(Panic) in try lent(&writer, held, value)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RefCell<Subject> in
                let number = try reader.number(UInt64.self)
                if number == 0 {
                    let state = try reader.number(Int8.self)
                    let made = RefCell(try value.decode(&reader))
                    made.borrow(as: state)
                    return made
                }
                reader.parts += 1
                let cells = IslandCells.of(entries)
                if let known = cells.named(number) as? LinkedRefCell<Subject>, let cell = known.named { return cell }
                let made = RefCell<Subject>(unread: ())
                LinkedRefCell(cells, number, value, made).link()
                return made
            })
    }
}
