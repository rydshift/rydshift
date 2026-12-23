// An atomic and a once cell lent to an island, each one cell whose value is in the island while it
// is lent (`IslandSyncCells.swift`).

/// An atomic with a number.
final class LinkedAtomic<Subject: RustAtomicValue>: LinkedSubject<Subject>, NumberedCell {
    private weak var atomic: RustAtomic<Subject>?

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Subject>, _ atomic: RustAtomic<Subject>) {
        self.atomic = atomic
        super.init(cells, number, value, shared: true)
        cells.name(self, number)
    }

    var named: RustAtomic<Subject>? { atomic }

    func link() {
        live = true
        atomic?.linking.set(self)
    }

    /// The value, or none where it came home.
    func load() -> Subject? {
        let value = self.value
        return asked(.get, { (_: inout IslandWriter) in }) { (reader: inout IslandReader) throws(Panic) in
            try value.decode(&reader)
        }
    }

    /// Whether the island stored `held`; not where the value came home.
    func store(_ held: Subject) -> Swift.Bool {
        let value = self.value
        let stored: Void? = asked(
            .set, { (writer: inout IslandWriter) throws(Panic) in try value.encode(held, &writer) },
            { (_: inout IslandReader) in })
        return stored != nil
    }

    /// `current` replaced by `new` where it is still the value, and what the value was.
    func exchange(_ current: Subject, _ new: Subject) -> (exchanged: Swift.Bool, original: Subject)? {
        let value = self.value
        return asked(
            .exchange,
            { (writer: inout IslandWriter) throws(Panic) in
                try value.encode(current, &writer)
                try value.encode(new, &writer)
            },
            { (reader: inout IslandReader) throws(Panic) in
                let exchanged = try reader.tag(of: "whether an atomic was exchanged")
                return (exchanged, try value.decode(&reader))
            })
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        let held = try value.decode(&reader)
        if let atomic {
            Subject.atomicStore(atomic, held, .SeqCst)
            atomic.linking.set(nil)
        }
        homed()
    }
}

/// A `OnceCell` or a `OnceLock` with a number.
final class LinkedOnce<Subject>: LinkedSubject<Subject>, NumberedCell {
    private weak var cell: OnceCell<Subject>?
    /// What it holds, once it holds a value, which never changes while it is lent.
    private var held: Subject?

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Subject>, _ cell: OnceCell<Subject>) {
        self.cell = cell
        super.init(cells, number, value, shared: true)
        cells.name(self, number)
    }

    var named: OnceCell<Subject>? { cell }

    func link() {
        live = true
        cell?.linking.set(self)
    }

    /// What it holds, which is none where it holds nothing, and none at all where it came home.
    func slot() -> Subject?? {
        if let held = homing.locked({ held }) { return .some(held) }
        let value = self.value
        let read: Subject?? = asked(.get, { (_: inout IslandWriter) in }) {
            (reader: inout IslandReader) throws(Panic) -> Subject? in
            guard try reader.tag(of: "whether a once cell holds a value") else { return nil }
            return try reader.shown { (reader: inout IslandReader) throws(Panic) in try value.decode(&reader) }
        }
        if case .some(.some(let found)) = read { homing.locked { held = found } }
        return read
    }

    /// Whether the island set it to `held`; none where it came home.
    func set(_ set: Subject) -> Swift.Bool? {
        let value = self.value
        let answer: Swift.Bool? = asked(
            .set, { (writer: inout IslandWriter) throws(Panic) in try value.encode(set, &writer) },
            { (reader: inout IslandReader) throws(Panic) in try reader.tag(of: "whether a once cell was set") })
        if answer == true { homing.locked { held = set } }
        return answer
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        let slot = try reader.tag(of: "whether a once cell holds a value") ? try value.decode(&reader) : nil
        homing.locked { held = nil }
        if let cell {
            cell.slot = slot
            cell.linking.set(nil)
        }
        homed()
    }
}
