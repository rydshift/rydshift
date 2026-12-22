/// `dyn AsRef<T>`, `dyn Borrow<T>`, `dyn AsMut<T>`, `dyn BorrowMut<T>` and `dyn ToString`: the value
/// each was made of, viewed through the concrete type's witness, and the glue that drops what it
/// owns. A shared view reads the value it was made of, which nothing changes while it is borrowed;
/// a mutable one lends through the place it was made from, or what its box holds.

public struct DynAsRef<Viewed>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let view: () throws(Panic) -> Viewed
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: AsRefWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Target == Viewed {
        view = { () throws(Panic) in try Viewing.asRef(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `AsRef`.
    public enum AsRef: AsRefWitness {
        public typealias Value = DynAsRef<Viewed>
        public typealias Target = Viewed

        public static func asRef(_ value: DynAsRef<Viewed>) throws(Panic) -> Viewed { try value.view() }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynBorrow<Viewed>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let view: () throws(Panic) -> Viewed
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: BorrowWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Borrowed == Viewed {
        view = { () throws(Panic) in try Viewing.borrow(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `Borrow`.
    public enum Borrow: BorrowWitness {
        public typealias Value = DynBorrow<Viewed>
        public typealias Borrowed = Viewed

        public static func borrow(_ value: DynBorrow<Viewed>) throws(Panic) -> Viewed { try value.view() }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynAsMut<Held>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let lend: () throws(Panic) -> Held
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: AsMutWitness>(
        _ place: MutRef<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Lent == Held {
        lend = { () throws(Panic) in try Viewing.asMut(place) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Viewing: AsMutWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAsMut<Held> where Viewing.Lent == Held {
        DynAsMut(ObjectPlace.shared(value), viewing, glue, layout)
    }

    public static func boxed<Viewing: AsMutWitness>(
        _ value: Box<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAsMut<Held> where Viewing.Lent == Held {
        DynAsMut(ObjectPlace.boxed(value), viewing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `AsMut`.
    public enum AsMut: AsMutWitness {
        public typealias Value = DynAsMut<Held>
        public typealias Lent = Held

        public static func asMut(_ value: MutRef<DynAsMut<Held>>) throws(Panic) -> Held { try value.value.lend() }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynBorrowMut<Viewed, Held>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let view: () throws(Panic) -> Viewed
    let lend: () throws(Panic) -> Held
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Viewing: BorrowMutWitness>(
        _ place: MutRef<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Viewing.Lent == Held, Viewing.Bound0.Borrowed == Viewed {
        view = { () throws(Panic) in try Viewing.Bound0.borrow(place.value) }
        lend = { () throws(Panic) in try Viewing.borrowMut(place) }
        self.glue = glue
        self.layout = layout
    }

    public static func shared<Viewing: BorrowMutWitness>(
        _ value: Viewing.Value, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynBorrowMut<Viewed, Held> where Viewing.Lent == Held, Viewing.Bound0.Borrowed == Viewed {
        DynBorrowMut(ObjectPlace.shared(value), viewing, glue, layout)
    }

    public static func boxed<Viewing: BorrowMutWitness>(
        _ value: Box<Viewing.Value>, _ viewing: Viewing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynBorrowMut<Viewed, Held> where Viewing.Lent == Held, Viewing.Bound0.Borrowed == Viewed {
        DynBorrowMut(ObjectPlace.boxed(value), viewing, glue, layout)
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's `Borrow`, its supertrait's.
    public enum Borrow: BorrowWitness {
        public typealias Value = DynBorrowMut<Viewed, Held>
        public typealias Borrowed = Viewed

        public static func borrow(_ value: DynBorrowMut<Viewed, Held>) throws(Panic) -> Viewed { try value.view() }
    }

    /// The object's own `BorrowMut`.
    public enum BorrowMut: BorrowMutWitness {
        public typealias Value = DynBorrowMut<Viewed, Held>
        public typealias Lent = Held
        public typealias Bound0 = Borrow

        public static func borrowMut(_ value: MutRef<DynBorrowMut<Viewed, Held>>) throws(Panic) -> Held {
            try value.value.lend()
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynToString: PlacedObject {
    public var placeAddress: PlaceAddress?
    let toStringCall: () throws(Panic) -> RustString
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Showing: ToStringWitness>(
        _ value: Showing.Value, _ showing: Showing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        toStringCall = { () throws(Panic) in try Showing.toString(value) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `ToString`.
    public enum ToString: ToStringWitness {
        public typealias Value = DynToString

        public static func toString(_ value: DynToString) throws(Panic) -> RustString { try value.toStringCall() }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}
