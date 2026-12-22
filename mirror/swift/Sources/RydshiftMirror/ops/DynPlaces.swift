/// `dyn Deref<Target = T>`, `dyn DerefMut<Target = T>`, `dyn Index<Idx, Output = T>` and
/// `dyn IndexMut<Idx, Output = T>`: the value each was made of, read through the concrete type's
/// witness, and the glue that drops what it owns. A shared one reads the value it was made of; a
/// mutable one lends through the place it was made from, or what its box holds.

public struct DynDeref<Viewed>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let view: () throws(Panic) -> Viewed
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: DerefWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Target == Viewed {
        view = { () throws(Panic) in try Viewing.deref(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `Deref`.
    public enum Deref: DerefWitness {
        public typealias Value = DynDeref<Viewed>
        public typealias Target = Viewed

        public static func deref(_ value: DynDeref<Viewed>) throws(Panic) -> Viewed { try value.view() }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynDerefMut<Viewed, Held>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let view: () throws(Panic) -> Viewed
    let lend: () throws(Panic) -> Held
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: DerefMutWitness>(
        _ place: MutRef<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Lent == Held, Viewing.Bound0.Target == Viewed {
        view = { () throws(Panic) in try Viewing.Bound0.deref(place.value) }
        lend = { () throws(Panic) in try Viewing.derefMut(place) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Viewing: DerefMutWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynDerefMut<Viewed, Held> where Viewing.Lent == Held, Viewing.Bound0.Target == Viewed {
        DynDerefMut(ObjectPlace.shared(value), viewing, glue, layout)
    }

    public static func boxed<Viewing: DerefMutWitness>(
        _ value: Box<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynDerefMut<Viewed, Held> where Viewing.Lent == Held, Viewing.Bound0.Target == Viewed {
        DynDerefMut(ObjectPlace.boxed(value), viewing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's `Deref`, its supertrait's.
    public enum Deref: DerefWitness {
        public typealias Value = DynDerefMut<Viewed, Held>
        public typealias Target = Viewed

        public static func deref(_ value: DynDerefMut<Viewed, Held>) throws(Panic) -> Viewed { try value.view() }
    }

    /// The object's own `DerefMut`.
    public enum DerefMut: DerefMutWitness {
        public typealias Value = DynDerefMut<Viewed, Held>
        public typealias Lent = Held
        public typealias Bound0 = Deref

        public static func derefMut(_ value: MutRef<DynDerefMut<Viewed, Held>>) throws(Panic) -> Held {
            try value.value.lend()
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynIndex<Key, Read>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let reading: (Key, Location) throws(Panic) -> Read
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Indexing: IndexWitness>(
        _ value: Indexing.Value, _ indexing: Indexing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Indexing.Idx == Key, Indexing.Output == Read {
        reading = { (index: Key, location: Location) throws(Panic) in try Indexing.index(value, index, at: location) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `Index`.
    public enum Index: IndexWitness {
        public typealias Value = DynIndex<Key, Read>
        public typealias Idx = Key
        public typealias Output = Read

        public static func index(_ value: DynIndex<Key, Read>, _ index: Key, at location: Location) throws(Panic) -> Read {
            try value.reading(index, location)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynIndexMut<Key, Read, Held>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let reading: (Key, Location) throws(Panic) -> Read
    let lend: (Key, Location) throws(Panic) -> Held
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Indexing: IndexMutWitness>(
        _ place: MutRef<Indexing.Value>, _ indexing: Indexing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Indexing.Idx == Key, Indexing.Lent == Held, Indexing.Bound0.Output == Read {
        reading = { (index: Key, location: Location) throws(Panic) in
            try Indexing.Bound0.index(place.value, index, at: location)
        }
        lend = { (index: Key, location: Location) throws(Panic) in try Indexing.indexMut(place, index, at: location) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Indexing: IndexMutWitness>(
        _ value: Indexing.Value, _ indexing: Indexing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIndexMut<Key, Read, Held> where Indexing.Idx == Key, Indexing.Lent == Held, Indexing.Bound0.Output == Read {
        DynIndexMut(ObjectPlace.shared(value), indexing, glue, layout)
    }

    public static func boxed<Indexing: IndexMutWitness>(
        _ value: Box<Indexing.Value>, _ indexing: Indexing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynIndexMut<Key, Read, Held> where Indexing.Idx == Key, Indexing.Lent == Held, Indexing.Bound0.Output == Read {
        DynIndexMut(ObjectPlace.boxed(value), indexing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's `Index`, its supertrait's.
    public enum Index: IndexWitness {
        public typealias Value = DynIndexMut<Key, Read, Held>
        public typealias Idx = Key
        public typealias Output = Read

        public static func index(_ value: Value, _ index: Key, at location: Location) throws(Panic) -> Read {
            try value.reading(index, location)
        }
    }

    /// The object's own `IndexMut`.
    public enum IndexMut: IndexMutWitness {
        public typealias Value = DynIndexMut<Key, Read, Held>
        public typealias Idx = Key
        public typealias Lent = Held
        public typealias Bound0 = Index

        public static func indexMut(_ value: MutRef<Value>, _ index: Key, at location: Location) throws(Panic) -> Held {
            try value.value.lend(index, location)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}
