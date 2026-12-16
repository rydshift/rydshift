import Synchronization

/// A trait object in an allocation the program and an island share, an `Rc<dyn Trait>` or an
/// `Arc<dyn Trait>` (`wire/objects.rs` of the island's codec). The program writes each of its
/// objects, whatever it is, as an entry of the holder the driver's island function for the trait
/// object makes, which the island holds a proxy of; it reads one of the island's as the island
/// value it holds the object by, which the driver's other function makes the object of.

/// The program's objects of one trait object an island holds.
final class IslandObjects<Object>: @unchecked Sendable {
    // Shared across threads safely: `entries` is read and written under `monitor`.
    let holder: ProxySlot<Object>
    let monitor = Monitor()
    /// The entry of the object in each allocation the island holds, by the allocation's link.
    var entries: [UInt64: UInt64] = [:]

    init(_ holder: ProxySlot<Object>) {
        self.holder = holder
    }

    /// The objects of the trait object `key` names that `entries`' island holds, where any were
    /// handed to it.
    static func existing(_ entries: IslandEntries, _ key: Swift.String) -> IslandObjects<Object>? {
        let name = "\(entries.key.description)/\(key)"
        let found = objectsMade.withLock { (made: inout [Swift.String: any AnyObject & Sendable]) -> (any AnyObject & Sendable)? in made[name] }
        return found as? IslandObjects<Object>
    }

    /// The objects of the trait object `key` names that `entries`' island holds, whose holder
    /// `holder` makes the first time.
    static func of(
        _ entries: IslandEntries, _ key: Swift.String, _ holder: () throws(Panic) -> ProxySlot<Object>
    ) throws(Panic) -> IslandObjects<Object> {
        if let found = existing(entries, key) { return found }
        let name = "\(entries.key.description)/\(key)"
        let fresh = IslandObjects(try holder())
        let kept = objectsMade.withLock { (made: inout [Swift.String: any AnyObject & Sendable]) -> any AnyObject & Sendable in
            if let found = made[name] { return found }
            made[name] = fresh
            return fresh
        }
        guard let objects = kept as? IslandObjects<Object> else {
            fatalError("rydshift: the objects of one trait object were held at two types")
        }
        return objects
    }

    /// The entry of `value`, the object in the allocation `link` names: the one the island holds
    /// it by, or a new one.
    func entry(_ link: UInt64, _ value: Object) -> UInt64 {
        monitor.locked { () -> UInt64 in
            if let entered = entries[link], holder.lookup(entered) != nil { return entered }
            let entry = holder.add(.owned(value))
            entries[link] = entry
            return entry
        }
    }

    /// Lets go of the entry of the object in the allocation `link` names, as the island let go of
    /// its proxy of it, which the program drops as the allocation's value.
    func letGo(_ link: UInt64) {
        let entry = monitor.locked { () -> UInt64? in entries.removeValue(forKey: link) }
        if let entry { holder.forget(entry) }
    }
}

/// The objects of each trait object each island holds, by the island's key and the object's: a
/// generic class has no stored static of its own.
private let objectsMade = Synchronization.Mutex<[Swift.String: any AnyObject & Sendable]>([:])

/// An object of the program's, which it holds by an entry of its own.
private let programObject: UInt8 = 0
/// An object of the island's, which the program holds a stand-in of.
private let islandObject: UInt8 = 1

extension IslandCodecs {
    /// The codec of the value of an allocation of a trait object shared with `entries`' island,
    /// which `key` names: an object of the program's is one entry of the holder `holder` makes for
    /// as long as the island holds it, and one of the island's crosses as `standIn`, its island
    /// value, which `shares` makes the object of.
    public static func object<Object, StandIn>(
        _ entries: IslandEntries, _ key: Swift.String,
        shares: @escaping (StandIn) throws(Panic) -> Object,
        holder: @escaping () throws(Panic) -> ProxySlot<Object>,
        standIn: IslandCodec<StandIn>
    ) -> IslandCodec<Object> {
        IslandCodec(
            encode: { (value: Object, writer: inout IslandWriter) throws(Panic) in
                guard let link = writer.sharing else {
                    fatalError("rydshift: a trait object was written outside the allocation it is shared in")
                }
                let objects = try IslandObjects.of(entries, key, holder)
                writer.number(programObject)
                writer.number(objects.entry(link, value))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Object in
                let tag = try reader.number(UInt8.self)
                switch tag {
                case programObject:
                    let entry = try reader.number(UInt64.self)
                    return try IslandObjects.of(entries, key, holder).holder.read(entry)
                case islandObject:
                    return try shares(try standIn.decode(&reader))
                default:
                    fatalError("rydshift: the island wrote a trait object of no kind \(tag)")
                }
            },
            letGo: { (link: UInt64) in IslandObjects<Object>.existing(entries, key)?.letGo(link) })
    }
}
