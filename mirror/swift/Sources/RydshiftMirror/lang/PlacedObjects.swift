import Synchronization

/// The objects that stand for a value of an island's own, each with where the island has it: a
/// shared reference to one the island gives back is the object, which Swift allocates elsewhere.
public enum PlacedObjects {
    private struct Placed {
        /// An object let go of may leave its address to another, which lies where Swift has it.
        weak var object: AnyObject?
        let address: Swift.UInt
    }

    private static let placed = Synchronization.Mutex<[ObjectIdentifier: Placed]>([:])
    /// Whether any object was placed, which a program no island gives one asks and nothing more.
    private static let isAny = Synchronization.Atomic<Swift.Bool>(false)
    /// How many are kept before those let go of are looked for, which doubles with what stays.
    private static let swept = Synchronization.Atomic<Swift.Int>(64)

    static func place(_ object: AnyObject, at address: Swift.UInt) {
        placed.withLock { (placed: inout [ObjectIdentifier: Placed]) in
            if placed.count >= swept.load(ordering: .relaxed) {
                placed = placed.filter { $0.value.object != nil }
                swept.store(Swift.max(64, placed.count &* 2), ordering: .relaxed)
            }
            placed[ObjectIdentifier(object)] = Placed(object: object, address: address)
        }
        isAny.store(true, ordering: .releasing)
    }

    /// Where the island has what `object` stands for, where it is one of an island's own.
    public static func address(_ object: AnyObject) -> Swift.UInt? {
        guard isAny.load(ordering: .acquiring) else { return nil }
        return placed.withLock { (placed: inout [ObjectIdentifier: Placed]) -> Swift.UInt? in
            guard let found = placed[ObjectIdentifier(object)], found.object === object else { return nil }
            return found.address
        }
    }
}
