import Synchronization

// An `Rc` or an `Arc` whose value crosses as bytes is one allocation the program and an island
// share, by a link either names it by: the program makes links with the top bit clear, the island
// with it set. Each side keeps a copy of the value, and the island holds a reference for each the
// program holds, so the counts, `get_mut` and the drop are Rust's (`wire/shared.rs` of the
// island's codec). The program tells it of each reference it makes or lets go of. It hands one
// over as its link, whether it lends it for the call, the value the first time it writes the link,
// and the references it held as it did besides the one it hands over, which the island reads only
// then; the island gives one as its link and the value, and shows one behind a shared reference the
// same way, which the program reads without holding. A weak reference has no value after it the
// island wrote: the program asks for it as it upgrades one.
//
// The cells, allocations and kept values in a value are the island's copy's from then on, and come
// back with the last strong reference, where the program let go of it or is to change the value.

/// A reference the program made or let go of, as the island's support numbers it.
enum IslandChange: UInt8 {
    case retainStrong = 0
    case releaseStrong = 1
    case retainWeak = 2
    case releaseWeak = 3
    /// One lent to the island is the island's from then on.
    case handStrong = 4
    case handWeak = 5
}

/// What of the value follows a weak reference the program writes.
enum IslandFollowing: UInt8 {
    case nothing = 0
    case value = 1
    case dropped = 2
}

/// The references the program held as it first shared an allocation, which the island holds as
/// it first reads it.
struct IslandShareCounts: Sendable {
    let strong: Swift.UInt
    let weak: Swift.UInt
}

/// What each side has of a shared value.
struct IslandShareState: Sendable {
    /// Whether the program has a copy of the value.
    var held: Swift.Bool
    /// Whether the value has parts that are the island's copy's.
    var hasParts: Swift.Bool
}

/// The island's half of an allocation the program shares with it: its link, and the lock its
/// changes are told under, so the island counts them in the order the program makes them.
// Its stored properties are constants, and what changes is behind its lock.
final class IslandLink: @unchecked Sendable {
    let entries: IslandEntries
    let key: Swift.String
    let id: UInt64
    /// Reads the value over the program's copy, which the allocation of the link holds.
    private let adopt: (inout IslandReader) throws(Panic) -> Void
    /// What the value's codec lets go of as the last strong reference is let go of.
    private let letGo: ((UInt64) -> Void)?
    private let state: Synchronization.Mutex<IslandShareState>
    /// Whether the program asked whether the allocation is one it lent from another crate's island.
    let checked = Synchronization.Atomic<Swift.Bool>(false)

    init(
        entries: IslandEntries, id: UInt64, held: Swift.Bool,
        adopt: @escaping (inout IslandReader) throws(Panic) -> Void,
        letGo: ((UInt64) -> Void)?
    ) {
        self.entries = entries
        key = entries.key.description
        self.id = id
        self.adopt = adopt
        self.letGo = letGo
        state = Synchronization.Mutex(IslandShareState(held: held, hasParts: false))
    }

    /// Asks the island through `export`, with the link and `flags`, and reads its answer.
    private func asked<Answer>(
        _ flags: [UInt8], _ export: () -> Void,
        _ read: (inout IslandReader) throws(Panic) -> Answer
    ) -> Answer {
        var writer = Island.begin()
        writer.number(id)
        for flag in flags { writer.number(flag) }
        do {
            var reader = try Island.asked(entries, writer, export)
            let answer = try read(&reader)
            try reader.finish()
            return answer
        } catch {
            fatalError("rydshift: the island panicked counting a reference to an allocation it shares, which runs no code that panics")
        }
    }

    /// Tells the island of `change`: true where no strong reference is left, the parts of the value
    /// that were in the island's copy back in the program's.
    private func told(_ change: IslandChange, _ state: IslandShareState) -> Swift.Bool {
        let returns = change == .releaseStrong && state.hasParts
        return asked([change.rawValue, returns ? 1 : 0], { entries.sharedHold() }) {
            (reader: inout IslandReader) throws(Panic) in
            let last = try reader.tag(of: "whether a reference was the last")
            if last && returns { try adopt(&reader) }
            if last && change == .releaseStrong { letGo?(id) }
            return last
        }
    }

    /// The allocation's strong and weak counts on both sides.
    func counts() -> (strong: Swift.UInt, weak: Swift.UInt) {
        asked([], { entries.sharedCounts() }) { (reader: inout IslandReader) throws(Panic) in
            let strong = try reader.number(UInt64.self)
            return (Swift.UInt(strong), Swift.UInt(try reader.number(UInt64.self)))
        }
    }

    /// Changes the program's count of `counts` by `change` and tells the island: true where no
    /// strong reference is left.
    func changed(_ change: IslandChange, of counts: RcCounts) -> Swift.Bool {
        if change == .releaseStrong { abandoning(counts) }
        return state.withLock { (state: inout IslandShareState) -> Swift.Bool in
            counts.step(change)
            return told(change, state)
        }
    }

    /// A strong reference more, made of one the program holds or one the island does. The
    /// program's copy, where it has one, is the value as it is, as no side changes a value a weak
    /// reference is left to.
    func upgraded(_ counts: RcCounts) -> Swift.Bool {
        state.withLock { (state: inout IslandShareState) -> Swift.Bool in
            if counts.heldStrong > 0 {
                counts.step(.retainStrong)
                _ = told(.retainStrong, state)
                return true
            }
            let wantsValue = !state.held
            let read = asked([wantsValue ? 1 : 0], { entries.sharedUpgrade() }) {
                (reader: inout IslandReader) throws(Panic) -> IslandShareState? in
                guard try reader.tag(of: "whether a weak reference upgraded") else { return nil }
                return wantsValue ? try self.read(&reader) : state
            }
            guard let read else { return false }
            state = read
            // The island made the strong reference already.
            counts.step(.retainStrong)
            return true
        }
    }

    /// The program's one strong reference let go of where it is the allocation's only one.
    func unwrapped(_ counts: RcCounts) -> Swift.Bool {
        abandoning(counts)
        return state.withLock { (state: inout IslandShareState) -> Swift.Bool in
            guard self.counts().strong == 1 else { return false }
            counts.step(.releaseStrong)
            _ = told(.releaseStrong, state)
            return true
        }
    }

    /// Gives the island what the program leaked a borrow of in the value, where it lets go of its
    /// last reference: no borrow it may still use outlives that.
    private func abandoning(_ counts: RcCounts) {
        guard counts.heldStrong == 1, state.withLock({ state in state.hasParts }) else { return }
        IslandCells.abandon(entries, id)
    }

    /// Reads the value as the island shows it over the program's copy, holding none of its parts.
    private func read(_ reader: inout IslandReader) throws(Panic) -> IslandShareState {
        let parts = reader.parts
        try reader.shown(adopt)
        return IslandShareState(held: true, hasParts: reader.parts > parts)
    }

    /// Reads the value a reference the island gave has after it.
    func shown(_ reader: inout IslandReader) throws(Panic) {
        let read = try read(&reader)
        state.withLock { (state: inout IslandShareState) in state = read }
    }

    /// Writes by `write` the value of the allocation the program first shares, which it held `held`
    /// references of, and the references it holds once it has handed over one, strong or weak as
    /// `handed` says, and those in the value. The value's parts are the island's copy's then.
    func share(
        _ writer: inout IslandWriter, _ held: IslandShareCounts, _ handed: (strong: Swift.UInt, weak: Swift.UInt),
        _ write: (inout IslandWriter) throws(Panic) -> Void
    ) throws(Panic) {
        let (lending, sharing, parts) = (writer.lending, writer.sharing, writer.parts)
        writer.inside[id] = handed
        writer.lending = 0
        writer.sharing = id
        try write(&writer)
        writer.sharing = sharing
        writer.lending = lending
        let hasParts = writer.parts > parts
        state.withLock { (state: inout IslandShareState) in state.hasParts = hasParts }
        let inside = writer.inside.removeValue(forKey: id) ?? handed
        writer.number(UInt64(held.strong &- inside.strong))
        writer.number(UInt64(held.weak &- inside.weak))
    }

    /// This link, where it is of `entries`' crate.
    func of(_ entries: IslandEntries) -> IslandLink {
        guard key == entries.key.description else {
            fatalError("rydshift: an allocation shared with one island's crate is linked to another's")
        }
        return self
    }

    /// The link of `allocation` to `entries`' crate, made where it has none, then with the
    /// references the program held: the counts are marked shared under the new link's lock, so a
    /// change another thread makes waits for the link.
    static func of<Element>(
        _ allocation: RcAllocation<Element>, _ entries: IslandEntries, _ value: IslandCodec<Element>, _ kind: Swift.String
    ) -> (link: IslandLink, held: IslandShareCounts?) {
        let counts = allocation.counts
        if let link = counts.shared { return (link.of(entries), nil) }
        let key = entries.key.description
        let made = IslandLink(
            entries: entries, id: IslandLinks.next(key), held: true, adopt: adopting(allocation, value),
            letGo: value.letGo)
        let held = made.state.withLock { (_: inout IslandShareState) -> IslandShareCounts? in
            let isFirst = counts.link.withLock { (link: inout IslandLink?) -> Swift.Bool in
                guard link == nil else { return false }
                link = made
                return true
            }
            guard isFirst else { return nil }
            let weak = counts.weakCount.bitwiseOr(RcCounts.linkedBit, ordering: .acquiringAndReleasing)
            let strong = counts.strongCount.bitwiseOr(
                RcCounts.linkedBit, ordering: .acquiringAndReleasing)
            return IslandShareCounts(strong: strong.oldValue, weak: weak.oldValue)
        }
        guard let held else { return (counts.linked().of(entries), nil) }
        IslandLinks.linked(key, made.id, SharedAllocation(allocation, lent: SharedAllocation.lending(value, kind)))
        return (made, held)
    }

    /// Reads a value by `value` over the copy `allocation` holds, for as long as the program does.
    static func adopting<Element>(
        _ allocation: RcAllocation<Element>, _ value: IslandCodec<Element>
    ) -> (inout IslandReader) throws(Panic) -> Void {
        let reached = SharedAllocation(allocation)
        return { (reader: inout IslandReader) throws(Panic) in
            let read = try value.decode(&reader)
            (reached.allocation as? RcAllocation<Element>)?.value = read
        }
    }
}

/// An allocation the program holds, which the link that names it reaches while it does.
// Its one property is set as it is made, and is only read from then on.
final class SharedAllocation: @unchecked Sendable {
    weak var allocation: AnyObject?
    /// The value, as a reference to it lends it, by the value's codec and its type's name.
    let lent: (AnyObject) -> IslandLentValue?

    init(_ allocation: AnyObject?, lent: @escaping (AnyObject) -> IslandLentValue? = { _ in nil }) {
        self.allocation = allocation
        self.lent = lent
    }

    /// How the value of an allocation of `Element`s, which crosses by `value`, is lent.
    static func lending<Element>(_ value: IslandCodec<Element>, _ kind: Swift.String) -> (AnyObject) -> IslandLentValue? {
        { (held: AnyObject) -> IslandLentValue? in
            guard let allocation = held as? RcAllocation<Element>, allocation.counts.heldStrong > 0 else { return nil }
            let reference = MutRef<Element>(get: { allocation.value }, set: { (left: Element) in allocation.value = left })
            return IslandLentValue(
                reference: reference, kind: kind, place: IslandParts.referred(reference, value),
                lying: { PlaceAddress(allocation.counts) })
        }
    }
}

/// The allocations each crate's island shares with the program, by link, and the number of the
/// next link the program makes, which a crate's support keeps of its own.
enum IslandLinks {
    private struct Crate {
        var allocations: [UInt64: SharedAllocation] = [:]
        var next: UInt64 = 0
    }

    private static let crates = Synchronization.Mutex<[Swift.String: Crate]>([:])

    /// The links the program makes have the top bit clear.
    private static let islandLink: UInt64 = 1 << 63

    static func next(_ key: Swift.String) -> UInt64 {
        crates.withLock { (crates: inout [Swift.String: Crate]) -> UInt64 in
            let next = crates[key, default: Crate()].next
            crates[key, default: Crate()].next = (next + 1) & (islandLink - 1)
            return next
        }
    }

    /// The allocation of `link`'s, where the program holds any of it.
    static func held(_ key: Swift.String, _ link: UInt64) -> AnyObject? {
        let found = crates.withLock { (crates: inout [Swift.String: Crate]) -> SharedAllocation? in
            crates[key]?.allocations[link]
        }
        return found?.allocation
    }

    /// The value of the allocation of `link`'s, where the program holds it.
    static func lent(_ key: Swift.String, _ link: UInt64) -> IslandLentValue? {
        let found = crates.withLock { (crates: inout [Swift.String: Crate]) -> SharedAllocation? in
            crates[key]?.allocations[link]
        }
        guard let found, let allocation = found.allocation else { return nil }
        return found.lent(allocation)
    }

    /// The allocation of `link`'s, which is `made`'s where no thread named one since.
    static func named(_ key: Swift.String, _ link: UInt64, _ made: SharedAllocation) -> AnyObject {
        let found = crates.withLock { (crates: inout [Swift.String: Crate]) -> SharedAllocation in
            if let found = crates[key]?.allocations[link], found.allocation != nil { return found }
            crates[key, default: Crate()].allocations[link] = made
            return made
        }
        guard let allocation = found.allocation ?? made.allocation else {
            fatalError("rydshift: an allocation an island gave was let go of as it was read")
        }
        return allocation
    }

    /// Notes `allocation`, which the program made, by its new link.
    static func linked(_ key: Swift.String, _ link: UInt64, _ allocation: SharedAllocation) {
        crates.withLock { (crates: inout [Swift.String: Crate]) in
            crates[key, default: Crate()].allocations[link] = allocation
        }
    }
}

extension IslandCodecs {
    /// The program's half of the allocation the island names `id`: one whose value it has not
    /// read, where it holds none.
    private static func named<Element>(
        _ entries: IslandEntries, _ id: UInt64, _ value: IslandCodec<Element>, _ kind: Swift.String
    ) -> RcAllocation<Element> {
        let key = entries.key.description
        guard let held = IslandLinks.held(key, id) else {
            // The link reaches the allocation that is made of it.
            let reached = SharedAllocation(nil, lent: SharedAllocation.lending(value, kind))
            let link = IslandLink(
                entries: entries, id: id, held: false,
                adopt: { (reader: inout IslandReader) throws(Panic) in
                    let read = try value.decode(&reader)
                    (reached.allocation as? RcAllocation<Element>)?.value = read
                }, letGo: value.letGo)
            let made = RcAllocation<Element>(unread: RcCounts(linked: link, strong: 0))
            reached.allocation = made
            return typed(IslandLinks.named(key, id, reached))
        }
        return typed(held)
    }

    /// The allocation a link names, at the one type it was made at.
    private static func typed<Element>(_ held: AnyObject) -> RcAllocation<Element> {
        guard let found = held as? RcAllocation<Element> else {
            fatalError("rydshift: an island gave an allocation of a type its link was not made at")
        }
        return found
    }

    /// `Rc<T>` or `Arc<T>`, an allocation the program shares with `entries`' island, whose value
    /// crosses by `value`. A reference written while the writer lends is the program's again once
    /// the call is over.
    public static func shared<Element>(
        _ entries: IslandEntries, _ value: IslandCodec<Element>, _ kind: Swift.String = ""
    ) -> IslandCodec<Rc<Element>> {
        IslandCodec(
            encode: { (handed: Rc<Element>, writer: inout IslandWriter) throws(Panic) in
                let allocation = handed.allocation
                if let home = elsewhere(allocation.counts, entries) {
                    return lentElsewhere(&writer, home, allocation, strong: true)
                }
                if writer.handing {
                    _ = allocation.counts.linked().changed(.handStrong, of: allocation.counts)
                    return
                }
                let (link, first) = IslandLink.of(allocation, entries, value, kind)
                let lends = writer.lending > 0
                writer.parts += 1
                writer.number(link.id)
                writer.bool(lends)
                writer.bool(first != nil)
                if let first {
                    try link.share(&writer, first, (1, 0)) { (writer: inout IslandWriter) throws(Panic) in
                        try value.encode(allocation.value, &writer)
                    }
                } else {
                    writer.uncounted()
                    writer.inside[link.id]?.strong += 1
                }
                if !lends { _ = allocation.counts.strongCount.wrappingSubtract(1, ordering: .relaxed) }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Rc<Element> in
                let id = try reader.number(UInt64.self)
                let found = named(entries, id, value, kind)
                reader.parts += 1
                // A value the program held no strong reference to is the island's as it is.
                if found.counts.heldStrong == 0, let link = found.counts.shared,
                    link.key == entries.key.description
                {
                    try link.shown(&reader)
                } else if found.counts.heldStrong == 0 {
                    found.value = try reader.shown(value.decode)
                } else {
                    _ = try reader.shown(value.decode)
                }
                let allocation = lentBack(entries, id, found, strong: true, given: reader.showing == 0)
                if allocation !== found && allocation.counts.heldStrong == 0 { allocation.value = found.value }
                // The island holds the reference it gave for the program already. One shown by a
                // shared reference is read through it, and none of it is the program's.
                if reader.showing == 0 {
                    _ = allocation.counts.strongCount.wrappingAdd(1, ordering: .relaxed)
                }
                return Rc(allocation: allocation)
            })
    }

    /// `Weak<T>` of what either holds, whose value crosses by `value`.
    public static func weak<Element>(
        _ entries: IslandEntries, _ value: IslandCodec<Element>, _ kind: Swift.String = ""
    ) -> IslandCodec<Weak<Element>> {
        IslandCodec(
            encode: { (handed: Weak<Element>, writer: inout IslandWriter) throws(Panic) in
                guard let allocation = handed.allocation else { return writer.bool(false) }
                if let home = elsewhere(allocation.counts, entries) {
                    return lentElsewhere(&writer, home, allocation, strong: false)
                }
                if writer.handing {
                    _ = allocation.counts.linked().changed(.handWeak, of: allocation.counts)
                    return
                }
                let (link, first) = IslandLink.of(allocation, entries, value, kind)
                let lends = writer.lending > 0
                writer.parts += 1
                writer.bool(true)
                writer.number(link.id)
                writer.bool(lends)
                if let first, first.strong > 0 {
                    writer.number(IslandFollowing.value.rawValue)
                    try link.share(&writer, first, (0, 1)) { (writer: inout IslandWriter) throws(Panic) in
                        try value.encode(allocation.value, &writer)
                    }
                } else if let first {
                    writer.number(IslandFollowing.dropped.rawValue)
                    writer.number(UInt64(0))
                    writer.number(UInt64(first.weak &- 1))
                    // The island makes its reference to a value dropped before it saw it of the
                    // pointer's metadata.
                    if let extent = value.extent { writer.number(extent(allocation.value)) }
                } else {
                    writer.number(IslandFollowing.nothing.rawValue)
                    writer.uncounted()
                    writer.inside[link.id]?.weak += 1
                }
                if !lends { _ = allocation.counts.weakCount.wrappingSubtract(1, ordering: .relaxed) }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Weak<Element> in
                guard try reader.tag(of: "whether a weak reference points anywhere") else { return Weak() }
                let id = try reader.number(UInt64.self)
                let allocation = lentBack(
                    entries, id, named(entries, id, value, kind), strong: false, given: reader.showing == 0)
                reader.parts += 1
                if reader.showing == 0 {
                    _ = allocation.counts.weakCount.wrappingAdd(1, ordering: .relaxed)
                }
                return Weak(allocation: allocation)
            })
    }

    /// The codec of a value behind a shared reference, as `value` writes it: one the program
    /// writes is lent for the call, and one it reads is shown, held by the island still.
    public static func lending<Value>(_ value: IslandCodec<Value>) -> IslandCodec<Value> {
        IslandCodec(
            encode: { (lent: Value, writer: inout IslandWriter) throws(Panic) in
                writer.lending += 1
                defer { writer.lending -= 1 }
                try value.encode(lent, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Value in
                try reader.shown(value.decode)
            })
    }
}
