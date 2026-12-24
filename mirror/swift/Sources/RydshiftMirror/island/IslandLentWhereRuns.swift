import Synchronization

/// A run of elements of the island's own it lends or moves to a program that reads addresses lies
/// where the island has it, as Rust's does in the island's memory, for as long as the program holds
/// it. Swift holds the elements by value, so their storage is kept in a table by where it lies in
/// Swift, weakly, beside where the island has the first of them and how they are laid out: a window
/// of no place of the program's made of that storage lies there (`MutSlice.islandLying`).
final class IslandLentRunPlaces: @unchecked Sendable {
    // Shared across threads safely: `placed` and `sweepAt` are read and written under `monitor`,
    // and `any` is atomic.
    static let shared = IslandLentRunPlaces()
    /// Whether any run was placed, so a window read while none is needs no lookup.
    private static let any = Atomic<Swift.Bool>(false)
    /// What every place of the island's own a value of the program's lies at stands for.
    static let lent = LentStorage()
    final class LentStorage: Sendable {}

    /// Whether any run was placed.
    static var anyPlaced: Swift.Bool { any.load(ordering: .acquiring) }
    private let monitor = Monitor()
    private var placed: [Swift.UInt: Placed] = [:]
    /// How many entries the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    private struct Placed {
        weak var storage: AnyObject?
        let at: Swift.UInt
        let row: ElementRow
    }

    /// `elements` as a run whose first element lies at `at`, each laid out in `row`s. An empty run
    /// has storage too, as Rust's lies somewhere.
    static func run<Element>(_ elements: [Element], at: Swift.UInt, _ row: ElementRow) -> ArraySlice<Element> {
        var storage = ContiguousArray(elements)
        if storage.isEmpty { storage.reserveCapacity(1) }
        // A contiguous array is frozen with its storage object as its one field.
        let object = Memory.recast(storage, to: AnyObject.self)
        if let base = start(storage[...]) {
            shared.monitor.locked {
                if shared.placed.count >= shared.sweepAt {
                    shared.placed = shared.placed.filter { entry in entry.value.storage != nil }
                    shared.sweepAt = Swift.max(64, shared.placed.count * 2)
                }
                shared.placed[base] = Placed(storage: object, at: at, row: row)
            }
            any.store(true, ordering: .releasing)
        }
        return storage[...]
    }

    /// Where the first of `elements` lies in the island, and how they are laid out there, while
    /// anything holds the storage of a run of the island's they are a window of.
    static func lying<Element>(_ elements: ArraySlice<Element>) -> (place: PlaceAddress, row: ElementRow)? {
        guard any.load(ordering: .acquiring), let first = start(elements) else { return nil }
        let index = Swift.UInt(bitPattern: elements.startIndex)
        let base = first &- index &* Swift.UInt(MemoryLayout<Element>.stride)
        let found = shared.monitor.locked { () -> (Swift.UInt, ElementRow)? in
            guard let entry = shared.placed[base] else { return nil }
            guard entry.storage != nil else {
                shared.placed[base] = nil
                return nil
            }
            return (entry.at, entry.row)
        }
        guard let found else { return nil }
        return (PlaceAddress(lent, dangling: found.0 &+ index &* found.1.size), found.1)
    }

    /// Where the first of `elements` lies in Swift, where they have storage.
    private static func start<Element>(_ elements: ArraySlice<Element>) -> Swift.UInt? {
        elements.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<Element>) -> Swift.UInt? in
            buffer.baseAddress.map { Swift.UInt(bitPattern: $0) }
        }
    }
}

extension MutSlice {
    /// Where the first element of a window of no place of the program's lies, and how its elements
    /// are laid out, where they are of a run the island lent as its own.
    var islandLying: (place: PlaceAddress, row: ElementRow)? {
        guard case .slice(let place) = storage, place.placeAddress == nil else { return nil }
        return IslandLentRunPlaces.lying(place.value)
    }

    /// How its elements are laid out where a reference to one keeps where it lies: as the program
    /// laid them out, or as the island did a run of its own.
    var placedRow: ElementRow? { row ?? islandLying?.row }
}

/// Where a run the island wrote is: in no allocation of the program's it keeps a copy of, from an
/// element of one, or at an address of the island's own, laid out in its rows.
enum RunPlacement {
    case nowhere
    case program(allocation: UInt64, first: UInt64)
    case island(at: Swift.UInt, row: ElementRow)
}
