// An atomic, a `OnceCell` or `OnceLock`, and a `Mutex` or `RwLock` lent to an island are each one
// cell whose value is in the island while it is lent (`wire/cells/` of the island's codec), as a
// `Cell` and a `RefCell` are (`IslandCells.swift`). An atomic reads and stores its value there,
// and changes it where it is still the value it read; a once cell reads what it holds once it
// holds one, which never changes while it is lent, and sets it only where it holds none; a lock is
// taken there, waiting where a thread of the island's holds it, with its value while it is held.
// Every thread of the program reaches an atomic, a `OnceLock` or a lock there while it is lent.

/// What links a value of the runtime's to the island its value is in, which any thread reads.
final class IslandLinking<Link: AnyObject>: @unchecked Sendable {
    private let monitor = Monitor()
    /// Held while a thread lends the cell, so another finds it lent, and not lent twice.
    private let lender = Monitor(.reentrant)
    private var held: Link?

    init() {}

    var current: Link? { monitor.locked { held } }

    func set(_ link: Link?) {
        monitor.locked { held = link }
    }

    /// Writes the cell with `body`, which finds whether it is lent and lends it, as one step.
    func lending(_ body: () throws(Panic) -> Void) throws(Panic) {
        try lender.locked(body)
    }
}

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
            atomic.linking.set(nil)
            Subject.atomicStore(atomic, held, .SeqCst)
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
            cell.linking.set(nil)
            cell.slot = slot
        }
        homed()
    }
}

/// What a lock of the program's asks of the island its value is in, which is none where the
/// loan is over and the lock is the program's own again.
protocol IslandLockLink: AnyObject {
    /// Takes the lock exclusively, waiting for it or not: false where another holds it.
    func take(wait: Swift.Bool) -> Swift.Bool?
    /// Reads it, waiting for a write to end or not: false where one prevents it.
    func read(wait: Swift.Bool) -> Swift.Bool?
    func released()
    /// Puts the value back as the exclusive guard drops: false where the loan is over.
    func put(poisons: Swift.Bool) -> Swift.Bool
    func poisoned() -> Swift.Bool?
    func clearPoison() -> Swift.Bool
}

/// What a `Mutex` and a `RwLock` are to the island alike.
protocol IslandLockable: AnyObject {
    associatedtype Subject
    var value: Subject { get set }
    var linking: IslandLinking<AnyObject> { get }
    /// How the program holds it: read (1), exclusively (-1) or not.
    var heldState: Int8 { get }
    func holdAsLeft(_ state: Int8, poisoned: Swift.Bool)
    /// Takes the value the island gave as the program takes or reads the lock there, which threads
    /// that read it at once each give.
    func adopt(_ value: Subject, poisoned: Swift.Bool)
}

/// A lock with a number. The program has its value while it holds it exclusively, and reads a copy
/// of it while it reads it.
final class LinkedLock<Lock: IslandLockable>: LinkedSubject<Lock.Subject>, NumberedCell, BorrowedCell, IslandLockLink {
    private weak var lock: Lock?
    var within: UInt64?
    /// Whether the value was lent as the program read it, and is the program's until it no
    /// longer reads it.
    private var lends = false

    init(_ cells: IslandCells, _ number: UInt64, _ value: IslandCodec<Lock.Subject>, _ lock: Lock) {
        self.lock = lock
        super.init(cells, number, value, shared: true)
        cells.name(self, number)
    }

    var named: Lock? { lock }

    func link() {
        live = true
        guard let lock else { return }
        lock.linking.set(self)
        lends = lock.heldState > 0
        if lock.heldState != 0 { cells.borrowed[number] = self }
    }

    func take(wait: Swift.Bool) -> Swift.Bool? {
        let value = self.value
        let lock = self.lock
        let taken: Swift.Bool? = asked(wait ? .lock : .take, { (_: inout IslandWriter) in }) {
            (reader: inout IslandReader) throws(Panic) -> Swift.Bool in
            if !wait, !(try reader.tag(of: "whether a lock was taken")) { return false }
            let poisoned = try reader.tag(of: "whether a lock is poisoned")
            let held = try value.decode(&reader)
            lock?.adopt(held, poisoned: poisoned)
            return true
        }
        if taken == true, Threads.current().id == lender { cells.borrowed[number] = self }
        return taken
    }

    func read(wait: Swift.Bool) -> Swift.Bool? {
        let value = self.value
        let lock = self.lock
        return asked(wait ? .read : .borrow, { (_: inout IslandWriter) in }) {
            (reader: inout IslandReader) throws(Panic) -> Swift.Bool in
            if !wait, !(try reader.tag(of: "whether a lock was read")) { return false }
            let poisoned = try reader.tag(of: "whether a lock is poisoned")
            let held = try reader.shown { (reader: inout IslandReader) throws(Panic) in try value.decode(&reader) }
            lock?.adopt(held, poisoned: poisoned)
            return true
        }
    }

    func released() {
        _ = asked(.release, { (_: inout IslandWriter) in }, { (_: inout IslandReader) in })
        if live, lends, lock?.heldState == 0 { keep() }
    }

    func put(poisons: Swift.Bool) -> Swift.Bool {
        cells.borrowed[number] = nil
        guard let lock else { return false }
        let value = self.value
        let held = lock.value
        let put: Void? = asked(
            .put,
            { (writer: inout IslandWriter) throws(Panic) in
                try value.encode(held, &writer)
                writer.bool(poisons)
            },
            { (_: inout IslandReader) in })
        return put != nil
    }

    func poisoned() -> Swift.Bool? {
        asked(.poisoned, { (_: inout IslandWriter) in }) { (reader: inout IslandReader) throws(Panic) in
            try reader.tag(of: "whether a lock is poisoned")
        }
    }

    func clearPoison() -> Swift.Bool {
        let cleared: Void? = asked(.clearPoison, { (_: inout IslandWriter) in }, { (_: inout IslandReader) in })
        return cleared != nil
    }

    /// Gives the island the value it was lent.
    private func keep() {
        lends = false
        cells.borrowed[number] = nil
        guard let lock else { return }
        cells.answered { () throws(Panic) in
            var writer = Island.begin()
            writer.handing = true
            try value.encode(lock.value, &writer)
        }
        act(.keep)
    }

    func leave() {
        if lends { return keep() }
        cells.borrowed[number] = nil
        if let lock { _ = put(.leave, lock.value) }
    }

    func home(_ reader: inout IslandReader) throws(Panic) {
        lends = false
        cells.borrowed[number] = nil
        let state = try reader.number(Int8.self)
        let poisoned = try reader.tag(of: "whether a lock is poisoned")
        let held = try reader.tag(of: "whether a lock holds its value") ? try value.decode(&reader) : nil
        if let lock {
            lock.linking.set(nil)
            lock.holdAsLeft(state, poisoned: poisoned)
            // A lock the program holds still has its value already.
            if let held { lock.value = held }
        }
        homed()
    }
}

/// The thread no thread is, which holds a lock a guard that was leaked holds.
private let leakedHolder = ThreadId(value: 0)

/// A `Mutex` of any value.
protocol AnyMutex {}

extension Mutex: AnyMutex {}

extension Mutex: IslandLockable {
    func adopt(_ given: Subject, poisoned: Swift.Bool) {
        monitor.locked {
            value = given
            poison.failed = poisoned
        }
    }

    var heldState: Int8 { monitor.locked { holder == nil ? 0 : -1 } }

    func holdAsLeft(_ state: Int8, poisoned: Swift.Bool) {
        monitor.locked {
            poison.failed = poisoned
            if state != 0 { holder = leakedHolder }
        }
    }

    var lockLink: (any IslandLockLink)? { linking.current as? any IslandLockLink }
}

extension RwLock: IslandLockable {
    func adopt(_ given: Subject, poisoned: Swift.Bool) {
        monitor.locked {
            value = given
            poison.failed = poisoned
        }
    }

    var heldState: Int8 {
        monitor.locked { writer != nil ? -1 : (readers.isEmpty ? 0 : 1) }
    }

    func holdAsLeft(_ state: Int8, poisoned: Swift.Bool) {
        monitor.locked {
            poison.failed = poisoned
            if state > 0 { readers[leakedHolder, default: 0] += 1 }
            if state < 0 { writer = leakedHolder }
        }
    }

    var lockLink: (any IslandLockLink)? { linking.current as? any IslandLockLink }
}

extension IslandCodecs {
    /// An atomic, whose value crosses by `value`.
    public static func atomic<Subject: RustAtomicValue>(
        _ entries: IslandEntries, _ value: IslandCodec<Subject>
    ) -> IslandCodec<RustAtomic<Subject>> {
        IslandCodec(
            encode: { (held: RustAtomic<Subject>, writer: inout IslandWriter) throws(Panic) in
                if isMoving(writer) {
                    writer.number(UInt64(0))
                    return try value.encode(held.loaded(.SeqCst), &writer)
                }
                try held.linking.lending { () throws(Panic) in
                    let cells = IslandCells.of(entries)
                    if lentElsewhere(&writer, held.linking.current, cells) { return }
                    let known = held.linking.current.flatMap { $0.usable(cells) ? $0 : nil }
                    let linked = known ?? LinkedAtomic(cells, cells.number(), value, held)
                    try share(&writer, linked, linked, held, linked.link) { (writer: inout IslandWriter) throws(Panic) in
                        try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                            try value.encode(held.loaded(.SeqCst), &writer)
                        }
                    }
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustAtomic<Subject> in
                let number = try reader.number(UInt64.self)
                if number == 0 { return RustAtomic(try value.decode(&reader)) }
                reader.parts += 1
                let cells = IslandCells.of(entries)
                if let known = cells.named(number) as? LinkedAtomic<Subject>, let atomic = known.named { return atomic }
                // The value is the island's to give, as the atomic is read.
                let made = RustAtomic<Subject>(Subject.unread)
                LinkedAtomic(cells, number, value, made).link()
                return made
            })
    }

    /// What a once cell holds: whether it holds a value, then the value.
    private static func slot<Subject>(
        _ slot: Subject?, _ value: IslandCodec<Subject>, _ writer: inout IslandWriter
    ) throws(Panic) {
        writer.bool(slot != nil)
        if let slot { try value.encode(slot, &writer) }
    }

    /// A `OnceCell` or a `OnceLock`, as `kind` says, whose value crosses by `value`.
    public static func once<Subject>(
        _ entries: IslandEntries, _ plain: IslandCodec<Subject>, kind: CellKind
    ) -> IslandCodec<OnceCell<Subject>> {
        let value = celled(entries, plain, moving: false)
        let movingValue = celled(entries, plain, moving: true)
        return IslandCodec(
            encode: { (held: OnceCell<Subject>, writer: inout IslandWriter) throws(Panic) in
                if isMoving(writer) {
                    writer.number(UInt64(0))
                    return try slot(held.slot, movingValue, &writer)
                }
                try held.linking.lending { () throws(Panic) in
                    let cells = IslandCells.of(entries)
                    if lentElsewhere(&writer, held.linking.current, cells) { return }
                    let known = held.linking.current.flatMap { $0.usable(cells) ? $0 : nil }
                    let linked = known ?? LinkedOnce(cells, cells.number(), value, held)
                    try share(&writer, linked, linked, held, linked.link) { (writer: inout IslandWriter) throws(Panic) in
                        try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                            try slot(held.slot, value, &writer)
                        }
                    }
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> OnceCell<Subject> in
                let number = try reader.number(UInt64.self)
                if number == 0 {
                    let made = OnceCell<Subject>(kind: kind)
                    if try reader.tag(of: "whether a once cell holds a value") { made.slot = try value.decode(&reader) }
                    return made
                }
                reader.parts += 1
                let cells = IslandCells.of(entries)
                if let known = cells.named(number) as? LinkedOnce<Subject>, let cell = known.named { return cell }
                let made = OnceCell<Subject>(kind: kind)
                LinkedOnce(cells, number, value, made).link()
                return made
            })
    }

    /// Writes what a lock lent holds: the value where the program does not hold it, as it is while
    /// it reads it.
    private static func lentLock<Lock: IslandLockable>(
        _ writer: inout IslandWriter, _ lock: Lock, _ poisoned: Swift.Bool, _ value: IslandCodec<Lock.Subject>,
        readers: Swift.Int
    ) throws(Panic) {
        let state = lock.heldState
        writer.number(Int32(state < 0 ? -1 : readers))
        writer.bool(poisoned)
        if state < 0 { return }
        if state == 0 {
            return try writer.moving { (writer: inout IslandWriter) throws(Panic) in
                try value.encode(lock.value, &writer)
            }
        }
        let lending = writer.lending
        writer.lending = max(lending, 1)
        try value.encode(lock.value, &writer)
        writer.lending = lending
    }

    /// A lock made by `make`, whose value crosses by `value`; `poisoned` and `readers` read how it is
    /// held.
    private static func lock<Lock: IslandLockable>(
        _ entries: IslandEntries, _ plain: IslandCodec<Lock.Subject>, _ make: @escaping (Lock.Subject?) -> Lock,
        poisoned: @escaping (Lock) -> Swift.Bool, readers: @escaping (Lock) -> Swift.Int
    ) -> IslandCodec<Lock> {
        let value = celled(entries, plain, moving: false)
        let movingValue = celled(entries, plain, moving: true)
        return IslandCodec(
            encode: { (held: Lock, writer: inout IslandWriter) throws(Panic) in
                if isMoving(writer) {
                    writer.number(UInt64(0))
                    // A `Mutex` is held or not, which it writes as a `bool`.
                    writer.number(held is AnyMutex ? abs(held.heldState) : held.heldState)
                    writer.bool(poisoned(held))
                    return try movingValue.encode(held.value, &writer)
                }
                try held.linking.lending { () throws(Panic) in
                    let cells = IslandCells.of(entries)
                    if lentElsewhere(&writer, held.linking.current, cells) { return }
                    let known = (held.linking.current as? LinkedLock<Lock>).flatMap { $0.usable(cells) ? $0 : nil }
                    let linked = known ?? LinkedLock(cells, cells.number(), value, held)
                    if !writer.handing { linked.within = writer.sharing }
                    try share(&writer, linked, linked, held, linked.link) { (writer: inout IslandWriter) throws(Panic) in
                        try lentLock(&writer, held, poisoned(held), value, readers: readers(held))
                    }
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Lock in
                let number = try reader.number(UInt64.self)
                if number == 0 {
                    let state = try reader.number(Int8.self)
                    let isPoisoned = try reader.tag(of: "whether a lock is poisoned")
                    let made = make(try value.decode(&reader))
                    made.holdAsLeft(state, poisoned: isPoisoned)
                    return made
                }
                reader.parts += 1
                let cells = IslandCells.of(entries)
                if let known = cells.named(number) as? LinkedLock<Lock>, let lock = known.named { return lock }
                let made = make(nil)
                LinkedLock(cells, number, value, made).link()
                return made
            })
    }

    /// A `Mutex`, whose value crosses by `value`.
    public static func mutex<Subject>(_ entries: IslandEntries, _ value: IslandCodec<Subject>) -> IslandCodec<Mutex<Subject>> {
        lock(
            entries, value, { (held: Subject?) in Mutex(unread: held) },
            poisoned: { (lock: Mutex<Subject>) in lock.monitor.locked { lock.poison.failed } },
            readers: { _ in 0 })
    }

    /// A `RwLock`, whose value crosses by `value`.
    public static func rwLock<Subject>(_ entries: IslandEntries, _ value: IslandCodec<Subject>) -> IslandCodec<RwLock<Subject>> {
        lock(
            entries, value, { (held: Subject?) in RwLock(unread: held) },
            poisoned: { (lock: RwLock<Subject>) in lock.monitor.locked { lock.poison.failed } },
            readers: { (lock: RwLock<Subject>) in lock.monitor.locked { lock.readers.values.reduce(0, +) } })
    }
}
