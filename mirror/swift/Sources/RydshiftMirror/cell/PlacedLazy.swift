// Where the value a lazy cell or lock makes lies: `offset` bytes into the cell, as Rust lays it out.

extension LazyCell {
    /// `force` and `Deref`, of the place where the value lies.
    public func forcePlaced(_ offset: Swift.UInt) throws(Panic) -> MutRef<Element> {
        RawPointers.fixed(try force(), at: PlaceAddress(self, offset: offset))
    }

    /// `force_mut` and `DerefMut` of a value held in a place, where it lies.
    public func forceMutPlaced(_ offset: Swift.UInt) throws(Panic) -> MutRef<Element> {
        try forceMut().placed(at: PlaceAddress(self, offset: offset))
    }
}

/// The value in the second variant of an enum laid out as `Holder`, a layout generic code is handed:
/// `Init` of a `LazyCell`'s state, and `Owned` of a `Cow`. Generated code names it of no library that
/// has it elsewhere.
public enum LaidSecondVariant<Holder: SortLayoutKind>: LaidKind {
    public static var row: Swift.UInt { Swift.UInt(Holder.rust.fieldOffset(1, 0)) }
}

/// The second field of a struct laid out as `Holder`: a `LazyLock`'s `data`.
public enum LaidSecondField<Holder: SortLayoutKind>: LaidKind {
    public static var row: Swift.UInt { Swift.UInt(Holder.rust.fieldOffset(0, 1)) }
}

/// `Deref` of a lazy cell or lock whose value lies where `Kind` says.
public enum PlacedLazy<Element, Kind: LaidKind>: DerefWitness where Kind.Row == Swift.UInt {
    public typealias Value = LazyCell<Element>
    public typealias Target = Element

    public static func deref(_ value: LazyCell<Element>) throws(Panic) -> Element { try value.force() }

    public static func derefLent(_ value: MutRef<LazyCell<Element>>) throws(Panic) -> MutRef<Element> {
        try value.value.forcePlaced(Kind.row)
    }
}

/// `DerefMut` of the same: what `Own` lends, where a reference to the value is its place.
public enum PlacedLazyMut<Own: DerefMutWitness, Element, Kind: LaidKind>: DerefMutWitness
where Own.Value == LazyCell<Element>, Kind.Row == Swift.UInt {
    public typealias Value = LazyCell<Element>
    public typealias Lent = Own.Lent
    public typealias Bound0 = PlacedLazy<Element, Kind>

    public static func derefMut(_ value: MutRef<LazyCell<Element>>) throws(Panic) -> Lent {
        let lent = try Own.derefMut(value)
        guard let place = lent as? MutRef<Element> else { return lent }
        return place.placed(at: PlaceAddress(value.value, offset: Kind.row)) as? Lent ?? lent
    }
}
