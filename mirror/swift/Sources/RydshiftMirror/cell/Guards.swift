/// `cell::Ref<T>`: a shared borrow of a `RefCell`, or of part of what one holds, which its drop
/// gives back.
public struct Ref<Element> {
    let read: () -> Element
    /// One more shared borrow of the cell, and one fewer.
    let retain: () -> Void
    let release: () -> Void
    /// Where what it borrows lies, where the program reads that (`RefCell.borrowPlaced`).
    var lying: PlaceAddress? = nil

    /// What it borrows, which `Deref` reads.
    public var value: Element { read() }

    /// What it borrows, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { RawPointers.fixed(value, at: lying) }

    /// The drop: one shared borrow fewer.
    public func drop() { release() }

    /// `Ref::clone`: one more shared borrow of the same cell.
    public static func clone(_ guarded: Ref<Element>) -> Ref<Element> {
        guarded.retain()
        return guarded
    }

    /// `Ref::map`: a borrow of what `project` makes of the value, which keeps the cell's borrow.
    public static func map<Part>(_ guarded: Ref<Element>, _ project: (Element) throws(Panic) -> Part) throws(Panic) -> Ref<Part> {
        let part = try project(guarded.value)
        return Ref<Part>(read: { part }, retain: guarded.retain, release: guarded.release)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = Ref<Element>

        public static func fmt(_ value: Ref<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = Ref<Element>

        public static func fmt(_ value: Ref<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

/// `cell::RefMut<T>`: the mutable borrow of a `RefCell`, or of part of what one holds, which its
/// drop gives back.
public struct RefMut<Element> {
    /// The place it borrows: `DerefMut`'s `&mut`.
    public let place: MutRef<Element>
    let release: () -> Void

    /// What it borrows, which `Deref` reads.
    public var value: Element { place.value }

    /// What it borrows, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { place }

    /// The drop: the cell borrowed no longer.
    public func drop() { release() }

    /// `RefMut::map`: a borrow of the place `project` makes of the value's, which keeps the cell's
    /// borrow.
    public static func map<Part>(_ guarded: RefMut<Element>, _ project: (MutRef<Element>) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> RefMut<Part>
    {
        RefMut<Part>(place: try project(guarded.place), release: guarded.release)
    }

    /// `map` of a value an object of the runtime's, which its `&mut` is.
    public static func mapObject<Part>(_ guarded: RefMut<Element>, _ project: (Element) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> RefMut<Part>
    {
        RefMut<Part>(place: try project(guarded.value), release: guarded.release)
    }

    /// `map` to a part an object of the runtime's, which is what its `&mut` is.
    public static func mapToObject<Part>(_ guarded: RefMut<Element>, _ project: (MutRef<Element>) throws(Panic) -> Part)
        throws(Panic) -> RefMut<Part>
    {
        let part = try project(guarded.place)
        return RefMut<Part>(place: MutRef(get: { part }, set: { _ in }), release: guarded.release)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RefMut<Element>

        public static func fmt(_ value: RefMut<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = RefMut<Element>

        public static func fmt(_ value: RefMut<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

extension RefMut {
    /// `map` from an object of the runtime's to a part that is one too.
    public static func mapObjects<Part>(_ guarded: RefMut<Element>, _ project: (Element) throws(Panic) -> Part)
        throws(Panic) -> RefMut<Part>
    {
        let part = try project(guarded.value)
        return RefMut<Part>(place: MutRef(get: { part }, set: { _ in }), release: guarded.release)
    }
}
