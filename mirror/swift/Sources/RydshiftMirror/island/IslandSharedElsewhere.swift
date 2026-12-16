import Synchronization

// An allocation linked to one crate's island crosses to another crate's where it is: every crate's
// island is in the program's memory, so the program asks the first for its pointer, or for one of
// the references it holds, and writes the second the pointer, uncounted. The second gives one back
// as any of its own; the program, finding by the pointer that it is one it lent, has the second
// surrender it and the first adopt it, which holds it for the program from then on
// (`shared/foreign.rs` of the codec).

/// What the program asks a link of an allocation it lends another crate's island.
enum IslandForeignAct: UInt8 {
    case location = 6
    case surrenderStrong = 7
    case surrenderWeak = 8
    case adoptStrong = 9
    case adoptWeak = 10
}

/// What follows the link of a strong or a weak reference another crate's island holds.
private let foreignStrong: UInt8 = 2
private let foreignWeak: UInt8 = 3

/// The allocations the program lent an island of another crate than theirs, by their pointers,
/// while it holds any of them: that island may give a reference to one back as one of its own.
private let lentElsewhereAt = Synchronization.Mutex<[[UInt64]: SharedAllocation]>([:])

extension IslandLink {
    /// Asks `act` of the allocation another crate's island is lent, and reads the pointer it
    /// answers.
    func foreign(_ act: IslandForeignAct, _ pointer: [UInt64]) -> [UInt64] {
        var writer = Island.begin()
        writer.number(id)
        writer.number(act.rawValue)
        let adopts = act == .adoptStrong || act == .adoptWeak
        if adopts { IslandCodecs.writePointer(&writer, pointer) }
        do {
            var reader = try Island.asked(entries, writer) { entries.sharedHold() }
            let answer = adopts ? [] : try IslandCodecs.readPointer(&reader)
            try reader.finish()
            return answer
        } catch {
            fatalError("rydshift: the island panicked finding an allocation it shares, which runs no code that panics")
        }
    }
}

/// Whether the program holds any reference to what `counts` counts.
private func holds(_ counts: RcCounts) -> Swift.Bool {
    counts.heldStrong > 0 || counts.weakCount.load(ordering: .acquiring) & ~RcCounts.linkedBit > 0
}

extension IslandCodecs {
    static func writePointer(_ writer: inout IslandWriter, _ words: [UInt64]) {
        writer.number(UInt8(clamping: words.count))
        for word in words { writer.number(word) }
    }

    static func readPointer(_ reader: inout IslandReader) throws(Panic) -> [UInt64] {
        var words: [UInt64] = []
        for _ in 0..<(try reader.number(UInt8.self)) { words.append(try reader.number(UInt64.self)) }
        return words
    }

    /// The link of `counts`' allocation to another crate's island than `entries`', where it has
    /// one.
    static func elsewhere(_ counts: RcCounts, _ entries: IslandEntries) -> IslandLink? {
        guard let link = counts.shared, link.key != entries.key.description else { return nil }
        return link
    }

    /// Writes a strong or a weak reference to `allocation`, linked to `home` of another crate's
    /// island, to this one as its pointer, which counts none: one lent is counted by the reference
    /// `home` holds for the program, and one moved by the one `home` surrenders, as is one handed
    /// over, which the island it was lent holds already.
    static func lentElsewhere<Element>(
        _ writer: inout IslandWriter, _ home: IslandLink, _ allocation: RcAllocation<Element>,
        strong: Swift.Bool
    ) {
        let counts = allocation.counts
        let lends = writer.lending > 0 && !writer.handing
        let pointer = home.foreign(
            lends ? .location : strong ? .surrenderStrong : .surrenderWeak, [])
        if !writer.handing {
            lentElsewhereAt.withLock { (lent: inout [[UInt64]: SharedAllocation]) in
                lent = lent.filter { entry in entry.value.allocation != nil }
                lent[pointer] = SharedAllocation(allocation)
            }
            writer.parts += 1
            if !strong { writer.bool(true) }
            writer.number(UInt64(0))
            writer.bool(lends)
            writer.number(strong ? foreignStrong : foreignWeak)
            writePointer(&writer, pointer)
        }
        guard !lends else { return }
        if strong {
            _ = counts.strongCount.wrappingSubtract(1, ordering: .relaxed)
        } else {
            _ = counts.weakCount.wrappingSubtract(1, ordering: .relaxed)
        }
    }

    /// The allocation of a reference `entries`' island gave or showed by its link `id`, where it
    /// is one the program lent it from another crate's island: the reference given is surrendered,
    /// and the island of that link holds it for the program. `allocation` is what the link names
    /// otherwise.
    static func lentBack<Element>(
        _ entries: IslandEntries, _ id: UInt64, _ allocation: RcAllocation<Element>,
        strong: Swift.Bool, given: Swift.Bool
    ) -> RcAllocation<Element> {
        guard let link = allocation.counts.shared else { return allocation }
        var (home, found) = (link, allocation)
        if link.key == entries.key.description {
            guard !lentElsewhereAt.withLock({ $0.isEmpty }),
                !link.checked.exchange(true, ordering: .relaxed)
            else { return allocation }
            let pointer = link.foreign(.location, [])
            let reached = lentElsewhereAt.withLock { (lent: inout [[UInt64]: SharedAllocation]) in lent[pointer] }
            guard let lent = reached?.allocation as? RcAllocation<Element>,
                let lentLink = lent.counts.shared, holds(lent.counts)
            else { return allocation }
            IslandLinks.linked(entries.key.description, id, SharedAllocation(lent))
            (home, found) = (lentLink, lent)
        }
        if given {
            let surrendered = IslandLink(
                entries: entries, id: id, held: false, adopt: { (_: inout IslandReader) in },
                letGo: nil
            ).foreign(strong ? .surrenderStrong : .surrenderWeak, [])
            _ = home.foreign(strong ? .adoptStrong : .adoptWeak, surrendered)
        }
        return found
    }
}
