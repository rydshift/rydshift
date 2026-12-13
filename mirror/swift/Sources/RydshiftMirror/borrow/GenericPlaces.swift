/// A class of the runtime's that exchanges what it holds with another of its class, whatever the
/// type generic code names it by.
protocol ExchangedWhole: AnyObject {
    func exchange(with other: AnyObject)
}

extension Iter: ExchangedWhole {
    func exchange(with other: AnyObject) {
        if let other = other as? Iter<Item> { swap(with: other) }
    }
}

/// The place generic code holds a `&mut` of a projection as, of what the `DerefMut`, `IndexMut` or
/// `SliceIndex` of a bound lends in the form of the type it is of: a `MutRef`, the window of a
/// slice, or an object of the runtime's.
public enum GenericPlaces {
    public static func place<Lent, Held>(_ lent: Lent, of _: Held.Type) -> MutRef<Held> {
        if Lent.self == MutRef<Held>.self { return unsafeBitCast(lent, to: MutRef<Held>.self) }
        if let window = lent as? any LentWindow, let place = window.windowPlace as? MutRef<Held> {
            return place
        }
        guard let held = lent as? Held else {
            preconditionFailure("rydshift: a bound lends what is not its target")
        }
        if let object = lent as? any ExchangedInPlace { return exchanged(object, held) }
        if let object = lent as? any ExchangedWhole {
            return MutRef(
                get: { held },
                set: { (written: Held) in object.exchange(with: written as AnyObject) },
                exchange: { (replacing: Held) in
                    object.exchange(with: replacing as AnyObject)
                    return replacing
                })
        }
        // Rust writes no value into an unsized place: a trait object's is only read.
        return MutRef(get: { held }, set: { (_: Held) in })
    }

    /// The same of an option of what is lent, as `get_mut` gives.
    public static func place<Lent, Held>(_ lent: Lent?, of held: Held.Type) -> MutRef<Held>? {
        lent.map { (lent: Lent) in place(lent, of: held) }
    }

    private static func exchanged<Object: ExchangedInPlace, Held>(
        _ object: Object, _ held: Held
    ) -> MutRef<Held> {
        MutRef(
            get: { held },
            set: { (written: Held) in
                if let written = written as? Object.Exchanged, written as AnyObject !== object {
                    _ = object.replace(with: written)
                }
            },
            exchange: { (replacing: Held) in
                guard let replacing = replacing as? Object.Exchanged,
                    let replaced = object.replace(with: replacing) as? Held
                else { preconditionFailure("rydshift: an exchange with what is of another type") }
                return replaced
            })
    }
}

/// A window of a slice, whose place generic code holds as a `MutRef` of the slice.
protocol LentWindow {
    var windowPlace: Any { get }
}

extension MutSlice: LentWindow {
    var windowPlace: Any { genericPlace }
}

/// `DerefMut` of an impl that lends a `&mut` of a type parameter's or a projection's, a `MutRef`,
/// where that is an object of the runtime's: a `&mut` of one is the object.
public enum ObjectLent<Own: DerefMutWitness, Held>: DerefMutWitness
where Own.Lent == MutRef<Held> {
    public typealias Value = Own.Value
    public typealias Lent = Held
    public typealias Bound0 = Own.Bound0

    public static func derefMut(_ value: MutRef<Own.Value>) throws(Panic) -> Held {
        try Own.derefMut(value).value
    }
}

/// The same where it is a slice, a `&mut` of which is a window of it.
public enum SliceLent<Own: DerefMutWitness, Element>: DerefMutWitness
where Own.Lent == MutRef<ArraySlice<Element>> {
    public typealias Value = Own.Value
    public typealias Lent = MutSlice<Element>
    public typealias Bound0 = Own.Bound0

    public static func derefMut(_ value: MutRef<Own.Value>) throws(Panic) -> MutSlice<Element> {
        MutSlice(slice: try Own.derefMut(value))
    }
}

/// `ObjectLent` of an `IndexMut`.
public enum IndexedObjectLent<Own: IndexMutWitness, Held>: IndexMutWitness
where Own.Lent == MutRef<Held> {
    public typealias Value = Own.Value
    public typealias Idx = Own.Idx
    public typealias Lent = Held
    public typealias Bound0 = Own.Bound0

    public static func indexMut(
        _ value: MutRef<Own.Value>, _ index: Own.Idx, at location: Location
    ) throws(Panic) -> Held {
        try Own.indexMut(value, index, at: location).value
    }
}

/// `SliceLent` of an `IndexMut`.
public enum IndexedSliceLent<Own: IndexMutWitness, Element>: IndexMutWitness
where Own.Lent == MutRef<ArraySlice<Element>> {
    public typealias Value = Own.Value
    public typealias Idx = Own.Idx
    public typealias Lent = MutSlice<Element>
    public typealias Bound0 = Own.Bound0

    public static func indexMut(
        _ value: MutRef<Own.Value>, _ index: Own.Idx, at location: Location
    ) throws(Panic) -> MutSlice<Element> {
        MutSlice(slice: try Own.indexMut(value, index, at: location))
    }
}
