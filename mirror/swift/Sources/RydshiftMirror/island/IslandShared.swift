import Synchronization

// An `Rc` or an `Arc` whose value crosses as bytes is one allocation the program and an island
// share, by a link either names it by: the program makes links with the top bit clear, the island
// with it set. Each side keeps a copy of the value, and the island holds a reference for each the
// program holds, so the counts, `get_mut` and the drop are Rust's (`wire/shared.rs` of the
// island's codec). The program tells it of each reference it makes or lets go of. It hands one
// over as its link, whether it lends it for the call, the strong and weak references it held as it
// first shared the allocation besides the one it hands over, which the island reads only of a link
// it has not read before, and the value; the island gives one as its link and the value, and
// shows one behind a shared reference the same way, which the program reads without holding. A
// side that holds no strong reference takes the value it is handed.

/// A reference the program made or let go of, as the island's support numbers it.
enum IslandChange: UInt8 {
    case retainStrong = 0
    case releaseStrong = 1
    case retainWeak = 2
    case releaseWeak = 3
}

/// The references the program held as it first shared an allocation, which the island holds as
/// it first reads it.
struct IslandShareCounts: Sendable {
    let strong: Swift.UInt
    let weak: Swift.UInt
}

/// The island's half of an allocation the program shares with it: its link, and the lock its
/// changes are told under, so the island counts them in the order the program makes them.
// Its stored properties are constants, and what changes is behind its lock.
final class IslandLink: @unchecked Sendable {
    let entries: IslandEntries
    let key: Swift.String
    let id: UInt64
    /// The references the program held as it made the link; none of a link the island made.
    private let state: Synchronization.Mutex<IslandShareCounts?>

    init(entries: IslandEntries, id: UInt64) {
        self.entries = entries
        key = entries.key.description
        self.id = id
        state = Synchronization.Mutex(nil)
    }

    /// Asks the island through `export`, with the link and `change`, and reads its answer.
    private func asked<Answer>(
        _ change: IslandChange?, _ export: () -> Void,
        _ read: (inout IslandReader) throws(Panic) -> Answer
    ) -> Answer {
        var writer = Island.begin()
        writer.number(id)
        if let change { writer.number(change.rawValue) }
        do {
            var reader = try Island.send(entries, writer, export)
            let answer = try read(&reader)
            try reader.finish()
            return answer
        } catch {
            fatalError("rydshift: the island panicked counting a reference to an allocation it shares, which runs no code that panics")
        }
    }

    /// Tells the island of `change`: true where no strong reference is left.
    private func told(_ change: IslandChange) -> Swift.Bool {
        asked(change, { entries.sharedHold() }) { (reader: inout IslandReader) throws(Panic) in
            try reader.tag(of: "whether a reference was the last")
        }
    }

    /// The allocation's strong and weak counts on both sides.
    func counts() -> (strong: Swift.UInt, weak: Swift.UInt) {
        asked(nil, { entries.sharedCounts() }) { (reader: inout IslandReader) throws(Panic) in
            let strong = try reader.number(UInt64.self)
            return (Swift.UInt(strong), Swift.UInt(try reader.number(UInt64.self)))
        }
    }

    /// Changes the program's count of `counts` by `change` and tells the island: true where no
    /// strong reference is left.
    func changed(_ change: IslandChange, of counts: RcCounts) -> Swift.Bool {
        state.withLock { (_: inout IslandShareCounts?) -> Swift.Bool in
            counts.step(change)
            return told(change)
        }
    }

    /// A strong reference more, made of one the program holds or one the island does. The
    /// program's copy is the value as it is, as no side changes a value a weak reference is left
    /// to.
    func upgraded(_ counts: RcCounts) -> Swift.Bool {
        state.withLock { (_: inout IslandShareCounts?) -> Swift.Bool in
            if counts.heldStrong > 0 {
                counts.step(.retainStrong)
                _ = told(.retainStrong)
                return true
            }
            let upgraded = asked(nil, { entries.sharedUpgrade() }) {
                (reader: inout IslandReader) throws(Panic) in
                try reader.tag(of: "whether a weak reference upgraded")
            }
            // The island made the strong reference already.
            if upgraded { counts.step(.retainStrong) }
            return upgraded
        }
    }

    /// The program's one strong reference let go of where it is the allocation's only one.
    func unwrapped(_ counts: RcCounts) -> Swift.Bool {
        state.withLock { (_: inout IslandShareCounts?) -> Swift.Bool in
            guard self.counts().strong == 1 else { return false }
            counts.step(.releaseStrong)
            _ = told(.releaseStrong)
            return true
        }
    }

    /// The references the program held as it made the link.
    var held: IslandShareCounts {
        state.withLock { (held: inout IslandShareCounts?) -> IslandShareCounts in
            held ?? IslandShareCounts(strong: 1, weak: 0)
        }
    }

    /// This link, where it is of `entries`' crate.
    func of(_ entries: IslandEntries) -> IslandLink {
        guard key == entries.key.description else {
            fatalError("rydshift: an allocation shared with one island's crate crossed to another's")
        }
        return self
    }

    /// The link of `counts` to `entries`' crate, made where it has none: the counts are marked
    /// shared under the new link's lock, so a change another thread makes waits for the link.
    static func of(_ counts: RcCounts, _ entries: IslandEntries) -> IslandLink {
        if let link = counts.link.load() { return link.of(entries) }
        let made = IslandLink(entries: entries, id: IslandLinks.next(entries.key.description))
        let linked = made.state.withLock { (held: inout IslandShareCounts?) -> Swift.Bool in
            guard counts.link.storeIfNil(made) === made else { return false }
            let weak = counts.weakCount.bitwiseOr(RcCounts.linkedBit, ordering: .acquiringAndReleasing)
            let strong = counts.strongCount.bitwiseOr(
                RcCounts.linkedBit, ordering: .acquiringAndReleasing)
            held = IslandShareCounts(strong: strong.oldValue, weak: weak.oldValue)
            return true
        }
        return linked ? made : counts.linked().of(entries)
    }
}

/// An allocation the program holds, which the link that names it reaches while it does.
// Its one property is set as it is made and read under the registry's lock.
final class SharedAllocation: @unchecked Sendable {
    weak var allocation: AnyObject?

    init(_ allocation: AnyObject) {
        self.allocation = allocation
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

    /// The allocation of `link`'s, made where the program holds none of it, and `made` where it is
    /// made.
    static func held(_ key: Swift.String, _ link: UInt64, _ made: SharedAllocation) -> SharedAllocation {
        crates.withLock { (crates: inout [Swift.String: Crate]) -> SharedAllocation in
            if let found = crates[key]?.allocations[link], found.allocation != nil { return found }
            crates[key, default: Crate()].allocations[link] = made
            return made
        }
    }

    /// Notes `allocation`, which the program made, by its new link.
    static func linked(_ key: Swift.String, _ link: UInt64, _ allocation: SharedAllocation) {
        crates.withLock { (crates: inout [Swift.String: Crate]) in
            crates[key, default: Crate()].allocations[link] = allocation
        }
    }
}

extension IslandCodecs {
    /// `Rc<T>` or `Arc<T>`, an allocation the program shares with `entries`' island, whose value
    /// crosses by `value`. A reference written while the writer lends is the program's again once
    /// the call is over.
    public static func shared<Element>(_ entries: IslandEntries, _ value: IslandCodec<Element>) -> IslandCodec<Rc<Element>> {
        IslandCodec(
            encode: { (handed: Rc<Element>, writer: inout IslandWriter) throws(Panic) in
                let counts = handed.allocation.counts
                let made = counts.link.load() == nil
                let link = IslandLink.of(counts, entries)
                if made { IslandLinks.linked(link.key, link.id, SharedAllocation(handed.allocation)) }
                let held = link.held
                writer.number(link.id)
                writer.bool(writer.lending > 0)
                // Those it held besides the one it hands over, which it lends or moves.
                writer.number(UInt64(held.strong &- 1))
                writer.number(UInt64(held.weak))
                if writer.lending == 0 { _ = counts.strongCount.wrappingSubtract(1, ordering: .relaxed) }
                try value.encode(handed.allocation.value, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Rc<Element> in
                let id = try reader.number(UInt64.self)
                let read = try value.decode(&reader)
                // One shown by a shared reference is read through it, and none of it is the
                // program's.
                let made: Swift.UInt = reader.showing > 0 ? 0 : 1
                let key = entries.key.description
                let allocation = RcAllocation(
                    read, counts: RcCounts(linked: IslandLink(entries: entries, id: id), strong: made))
                let held = IslandLinks.held(key, id, SharedAllocation(allocation))
                guard held.allocation !== allocation else { return Rc(allocation: allocation) }
                guard let found = held.allocation as? RcAllocation<Element>, found.counts.link.load()?.key == key
                else {
                    fatalError("rydshift: an island gave an allocation of a type its link was not made at")
                }
                // A value the program held no strong reference to is the island's as it is.
                if found.counts.heldStrong == 0 { found.value = read }
                // The island holds the reference it gave for the program already.
                _ = found.counts.strongCount.wrappingAdd(made, ordering: .relaxed)
                return Rc(allocation: found)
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
                reader.showing += 1
                defer { reader.showing -= 1 }
                return try value.decode(&reader)
            })
    }
}
