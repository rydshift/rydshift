import Synchronization

/// The counts of the allocations `into_raw` gave a pointer of that is an object of the runtime's,
/// each by that object. Rust leaves such a reference alive until `from_raw` takes it back, so the
/// table holds the object. A pointer to a value Swift holds by value needs none: where it lies is
/// in the counts.
private struct GivenObjects: @unchecked Sendable {
    var held: [ObjectIdentifier: (object: AnyObject, counts: RcCounts, pointers: Swift.Int)] = [:]

    mutating func give(_ object: AnyObject, _ counts: RcCounts) {
        let key = ObjectIdentifier(object)
        held[key] = (object, counts, (held[key]?.pointers ?? 0) + 1)
    }

    mutating func take(_ key: ObjectIdentifier) -> RcCounts? {
        guard let entry = held[key] else { return nil }
        held[key] = entry.pointers == 1 ? nil : (entry.object, entry.counts, entry.pointers - 1)
        return entry.counts
    }
}

private let given = Synchronization.Mutex(GivenObjects())

/// An object handed into the lock of the table, which no other thread reaches it through.
private struct Handed: @unchecked Sendable {
    let object: AnyObject
}

private func ungiven() -> Never {
    fatalError("rydshift: `from_raw` of a pointer `into_raw` gave none of")
}

extension Rc {
    /// Where the value lies: an object of the runtime's where it is, a trait object where what it
    /// was made of does, and any other in the counts, which every `Rc` of the allocation shares.
    var lying: PlaceAddress {
        let value = self.value
        if Subject.self is AnyClass { return PlaceAddress(value as AnyObject) }
        return RawPointers.placeAddress(ofObject: value) ?? PlaceAddress(allocation.counts)
    }

    /// Keeps the counts of a pointer to what lies at `address`, unless the address has them.
    private func give(_ address: PlaceAddress) {
        guard !(address.storage is RcCounts) else { return }
        let handed = Handed(object: address.storage)
        given.withLock { table in table.give(handed.object, allocation.counts) }
    }

    /// The reference a pointer to `value`, which lies at `address`, was given for.
    private static func taken(_ value: Subject, _ address: PlaceAddress?) -> Rc<Subject> {
        guard let storage = address?.storage else { ungiven() }
        if let counts = storage as? RcCounts {
            return Rc(allocation: RcAllocation(value, counts: counts))
        }
        let key = ObjectIdentifier(storage)
        guard let counts = given.withLock({ table in table.take(key) }) else { ungiven() }
        return Rc(allocation: RcAllocation(value, counts: counts))
    }

    /// `into_raw` of a value Swift holds by value, which no write reaches.
    public func intoRaw() -> MutRef<Subject> {
        let lying = self.lying
        give(lying)
        return RawPointers.fixed(value, at: lying)
    }

    /// `into_raw` of an object of the runtime's, which the pointer is.
    public func intoRawObject() -> Subject where Subject: AnyObject {
        give(lying)
        return value
    }

    /// `into_raw` of a slice.
    public func intoRawSlice<Element>() -> MutSlice<Element> where Subject == ArraySlice<Element> {
        MutSlice(slice: intoRaw())
    }

    /// `from_raw` of a pointer to a value Swift holds by value.
    public static func fromRaw(_ pointer: MutRef<Subject>?) -> Rc<Subject> {
        guard let pointer else { ungiven() }
        return taken(pointer.value, RawPointers.placeAddress(dynamic: pointer))
    }

    /// `from_raw` of a pointer to an object of the runtime's.
    public static func fromRawObject(_ pointer: Subject?) -> Rc<Subject> where Subject: AnyObject {
        guard let pointer else { ungiven() }
        return taken(pointer, PlaceAddress(pointer))
    }

    /// `from_raw` of a pointer to a slice.
    public static func fromRawSlice<Element>(_ pointer: MutSlice<Element>?) -> Rc<Subject>
    where Subject == ArraySlice<Element> {
        guard case .slice(let place)? = pointer?.storage else { ungiven() }
        return taken(place.value, place.placeAddress)
    }
}

extension RawPointers {
    /// A pointer to a value Swift holds by value as one to the trait object `making` makes of it.
    public static func unsized<Element, Object>(
        _ pointer: MutRef<Element>?, _ making: (MutRef<Element>) -> Object
    ) -> MutRef<Object>? {
        pointer.map { place in fixed(making(place), at: place.placeAddress) }
    }

    /// A pointer to an object of the runtime's as one to the trait object `making` makes of it.
    public static func unsized<Element, Object>(
        object pointer: Element?, _ making: (MutRef<Element>) -> Object
    ) -> MutRef<Object>? where Element: AnyObject {
        pointer.map { element in
            let address = PlaceAddress(element)
            return fixed(making(MutRef(get: { element }, set: { _ in }).placed(at: address)), at: address)
        }
    }

    /// A pointer to a value Swift holds by value as one to what keeps a copy of it, which the place
    /// `making` makes of its place makes again at each read and writes back.
    public static func viewed<Element, Object>(
        _ pointer: MutRef<Element>?, _ making: (MutRef<Element>) -> MutRef<Object>
    ) -> MutRef<Object>? {
        pointer.map { place in making(place).placed(at: place.placeAddress) }
    }
}
