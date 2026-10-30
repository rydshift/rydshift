/// `cell::Ref<T>`: a shared borrow of a `RefCell`, or of part of what one holds, which its drop
/// gives back.
public struct Ref<T> {
    let read: () -> T
    /// One more shared borrow of the cell, and one fewer.
    let retain: () -> Void
    let release: () -> Void

    /// What it borrows, which `Deref` reads.
    public var value: T { read() }

    /// The drop: one shared borrow fewer.
    public func drop() { release() }

    /// `Ref::clone`: one more shared borrow of the same cell.
    public static func clone(_ guarded: Ref<T>) -> Ref<T> {
        guarded.retain()
        return guarded
    }

    /// `Ref::map`: a borrow of what `project` makes of the value, which keeps the cell's borrow.
    public static func map<Part>(_ guarded: Ref<T>, _ project: (T) throws(Panic) -> Part) throws(Panic) -> Ref<Part> {
        let part = try project(guarded.value)
        return Ref<Part>(read: { part }, retain: guarded.retain, release: guarded.release)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Ref<T>

        public static func fmt(_ value: Ref<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = Ref<T>

        public static func fmt(_ value: Ref<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

/// `cell::RefMut<T>`: the mutable borrow of a `RefCell`, or of part of what one holds, which its
/// drop gives back.
public struct RefMut<T> {
    /// The place it borrows: `DerefMut`'s `&mut`.
    public let place: MutRef<T>
    let release: () -> Void

    /// What it borrows, which `Deref` reads.
    public var value: T { place.value }

    /// The drop: the cell borrowed no longer.
    public func drop() { release() }

    /// `RefMut::map`: a borrow of the place `project` makes of the value's, which keeps the cell's
    /// borrow.
    public static func map<Part>(_ guarded: RefMut<T>, _ project: (MutRef<T>) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> RefMut<Part>
    {
        RefMut<Part>(place: try project(guarded.place), release: guarded.release)
    }

    /// `map` of a value an object of the runtime's, which its `&mut` is.
    public static func mapObject<Part>(_ guarded: RefMut<T>, _ project: (T) throws(Panic) -> MutRef<Part>)
        throws(Panic) -> RefMut<Part>
    {
        RefMut<Part>(place: try project(guarded.value), release: guarded.release)
    }

    /// `map` to a part an object of the runtime's, which is what its `&mut` is.
    public static func mapToObject<Part>(_ guarded: RefMut<T>, _ project: (MutRef<T>) throws(Panic) -> Part)
        throws(Panic) -> RefMut<Part>
    {
        let part = try project(guarded.place)
        return RefMut<Part>(place: MutRef(get: { part }, set: { _ in }), release: guarded.release)
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RefMut<T>

        public static func fmt(_ value: RefMut<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = RefMut<T>

        public static func fmt(_ value: RefMut<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }
}

extension RefMut {
    /// `map` from an object of the runtime's to a part that is one too.
    public static func mapObjects<Part>(_ guarded: RefMut<T>, _ project: (T) throws(Panic) -> Part)
        throws(Panic) -> RefMut<Part>
    {
        let part = try project(guarded.value)
        return RefMut<Part>(place: MutRef(get: { part }, set: { _ in }), release: guarded.release)
    }
}
