import Synchronization

/// Text of the island's own it lends a program that reads addresses lies where the island has it, as
/// Rust's does in the island's memory, for as long as the program holds it. Swift's text lies where
/// its bytes do, so the storage of those bytes is kept in a table by where it lies in Swift, weakly,
/// beside where the island has the text: a piece of the text is a slice of that storage, and lies as
/// far into it, and once the program holds none of it the entry is stale.
final class IslandLentTextPlaces: @unchecked Sendable {
    // Shared across threads safely: `placed` and `sweepAt` are read and written under `monitor`,
    // and `any` is atomic.
    static let shared = IslandLentTextPlaces()
    /// Whether any text was placed, so what asks while none is needs no lookup.
    private static let any = Atomic<Swift.Bool>(false)
    private let monitor = Monitor()
    private var placed: [Swift.UInt: Placed] = [:]
    /// How many entries the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    private struct Placed {
        weak var storage: AnyObject?
        let at: Swift.UInt
    }

    /// `bytes` as text that lies at `at`.
    static func text(_ bytes: [UInt8], at: Swift.UInt) -> Str {
        Str(bytes: shared.stored(bytes, at: at)[...])
    }

    /// `bytes` as those of a string whose buffer lies at `at`, with room for `capacity` of them, so
    /// it moves where Rust's does: once the string outgrows it.
    static func bytes(_ bytes: [UInt8], at: Swift.UInt, capacity: Swift.UInt) -> [UInt8] {
        // An array made of a contiguous one shares its storage.
        Array(shared.stored(bytes, at: at, capacity: Swift.Int(clamping: capacity)))
    }

    /// Whether any text was placed.
    static var anyPlaced: Swift.Bool { any.load(ordering: .acquiring) }

    /// Where the island has `text`, where it is text of the island's own it placed.
    static func islandAddress(_ text: Str) -> Swift.UInt? {
        guard anyPlaced, let start = text.lying else { return nil }
        let first = Swift.UInt(bitPattern: text.bytes.startIndex)
        return shared.lying(start &- first).map { (at: Swift.UInt) in at &+ first }
    }

    /// `bytes` in storage of their own with room for `capacity` of them, which lies at `at` for as
    /// long as anything holds it. Empty text has storage too, as Rust's lies somewhere.
    private func stored(_ bytes: [UInt8], at: Swift.UInt, capacity: Swift.Int = 0) -> ContiguousArray<UInt8> {
        var storage = ContiguousArray(bytes)
        storage.reserveCapacity(Swift.max(capacity, 1))
        // A contiguous array is frozen with its storage object as its one field.
        let object = Memory.recast(storage, to: AnyObject.self)
        let base = storage.withUnsafeBufferPointer { (buffer) -> Swift.UInt? in
            buffer.baseAddress.map { Swift.UInt(bitPattern: $0) }
        }
        if let base {
            monitor.locked {
                if placed.count >= sweepAt {
                    placed = placed.filter { entry in entry.value.storage != nil }
                    sweepAt = Swift.max(64, placed.count * 2)
                }
                placed[base] = Placed(storage: object, at: at)
            }
            IslandLentTextPlaces.any.store(true, ordering: .releasing)
        }
        return storage
    }

    /// Where the storage `text` is a slice of lies in Swift, where it has storage.
    static func base(_ text: Str) -> Swift.UInt? {
        text.lying.map { (start) in start &- Swift.UInt(bitPattern: text.bytes.startIndex) }
    }

    /// Where the island has the first byte of the storage that lies at `base` in Swift, while
    /// anything holds that storage.
    func lying(_ base: Swift.UInt) -> Swift.UInt? {
        guard IslandLentTextPlaces.anyPlaced else { return nil }
        return monitor.locked { () -> Swift.UInt? in
            guard let entry = placed[base] else { return nil }
            guard entry.storage != nil else {
                placed[base] = nil
                return nil
            }
            return entry.at
        }
    }
}

extension Str {
    /// Where Rust's text lies: where the island has it, for text of its own it lent a program that
    /// reads addresses, and otherwise where its first byte lies in the storage of the bytes it is a
    /// view of; none where those have no storage.
    var placedAt: Swift.UInt? {
        guard let start = lying else { return nil }
        let first = Swift.UInt(bitPattern: bytes.startIndex)
        guard let at = IslandLentTextPlaces.shared.lying(start &- first) else {
            // Text made of bytes whose places the program reads lies where they do, and text of a
            // buffer an owned conversion handed on, where the buffer did.
            return BytesTextPlaces.shared.lying(start &- first, first)
                ?? OwnedTextPlaces.shared.lying(start &- first, first) ?? start
        }
        return at &+ first
    }
}
