// Where what the impls of `AsRef`, `Borrow` and `Deref` lend lies: `asRefLent`, `borrowLent` and
// `derefLent` of each impl of the standard library's that lends a part of a place.

/// `AsRef<[T]>`, `Borrow<[T]>` and `Deref` of a vector or an array whose elements lie as `Kind`
/// says: all of its row.
public enum PlacedRow<Access: RangeIndexAccess, Kind: LaidKind>: AsRefWitness, BorrowWitness, DerefWitness
where Kind.Row == ElementRow {
    public typealias Value = Access.Value
    public typealias Target = ArraySlice<Access.Element>
    public typealias Borrowed = ArraySlice<Access.Element>

    public static func asRef(_ value: Value) throws(Panic) -> Target { Access.shared(value) }
    public static func borrow(_ value: Value) throws(Panic) -> Target { Access.shared(value) }
    public static func deref(_ value: Value) throws(Panic) -> Target { Access.shared(value) }

    public static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { lent(value) }
    public static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { lent(value) }
    public static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { lent(value) }

    private static func lent(_ value: MutRef<Value>) -> MutRef<Target> { LaidRow<Access, Kind>.of(value).lent }
}

/// `AsMut<[T]>`, `BorrowMut<[T]>` and `DerefMut` of the same: the window of all of its row.
public enum PlacedRowMut<Access: RangeIndexAccess, Kind: LaidKind>:
    AsMutWitness, BorrowMutWitness, DerefMutWitness
where Kind.Row == ElementRow {
    public typealias Value = Access.Value
    public typealias Lent = MutSlice<Access.Element>
    public typealias Bound0 = PlacedRow<Access, Kind>

    public static func asMut(_ value: MutRef<Value>) throws(Panic) -> Lent { LaidRow<Access, Kind>.of(value) }
    public static func borrowMut(_ value: MutRef<Value>) throws(Panic) -> Lent { LaidRow<Access, Kind>.of(value) }
    public static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent { LaidRow<Access, Kind>.of(value) }
}

extension RawPointers {
    /// `value`, lent by an impl that says no more of where it lies: text, which says so itself, and
    /// any other as a reference of no place.
    public static func lent<Element>(_ value: Element) -> MutRef<Element> {
        if let text = value as? Str, let placed = placedText(text) as? MutRef<Element> { return placed }
        return fixed(value)
    }
}

extension Itself {
    public static func asRefLent(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }
    public static func borrowLent(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }
    public static func derefLent(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { value }
}

extension BorrowedThrough {
    public static func borrowLent(_ value: MutRef<MutRef<Held>>) throws(Panic) -> MutRef<Held> { value.value }
    public static func derefLent(_ value: MutRef<MutRef<Held>>) throws(Panic) -> MutRef<Held> { value.value }
}

extension AsRefThrough {
    public static func asRefLent(_ value: MutRef<MutRef<Inner.Value>>) throws(Panic) -> MutRef<Inner.Target> {
        try Inner.asRefLent(value.value)
    }
}

extension MutSlice.Shared {
    public static func asRefLent(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutRef<ArraySlice<Subject>> {
        value.value.lent
    }

    public static func borrowLent(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutRef<ArraySlice<Subject>> {
        value.value.lent
    }

    public static func derefLent(_ value: MutRef<MutSlice<Subject>>) throws(Panic) -> MutRef<ArraySlice<Subject>> {
        value.value.lent
    }
}

extension Str.AsBytes {
    public static func asRefLent(_ value: MutRef<Str>) throws(Panic) -> MutRef<ArraySlice<Swift.UInt8>> {
        RawPointers.placedBytes(value.value)
    }
}

extension RustString.AsBytes {
    public static func asRefLent(_ value: MutRef<RustString>) throws(Panic) -> MutRef<ArraySlice<Swift.UInt8>> {
        RawPointers.placedBytes(value.value.str)
    }
}

extension Box {
    /// The place of what it holds, which lies where the box keeps it.
    var lentPlace: MutRef<Subject> {
        MutRef<Subject>(get: { self.value }, set: { (written: Subject) in self.value = written }).placed(at: lying)
    }
}

extension Box.Contents {
    public static func asRefLent(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> { lent(value.value) }
    public static func borrowLent(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> { lent(value.value) }
    public static func derefLent(_ value: MutRef<Box<Subject>>) throws(Panic) -> MutRef<Subject> { lent(value.value) }

    private static func lent(_ boxed: Box<Subject>) -> MutRef<Subject> {
        RawPointers.fixed(boxed.value, at: boxed.lying)
    }
}

extension Rc {
    /// What it holds, as a reference that keeps where it lies.
    public var placed: MutRef<Subject> { RawPointers.fixed(value, at: lying) }
}

extension RawPointers {
    /// Where what a counted pointer holds lies.
    public static func placeAddress<Subject>(ofGuard counted: Rc<Subject>) -> PlaceAddress? { counted.lying }
}

extension Rc.Contents {
    public static func asRefLent(_ value: MutRef<Rc<Subject>>) throws(Panic) -> MutRef<Subject> { value.value.placed }
    public static func borrowLent(_ value: MutRef<Rc<Subject>>) throws(Panic) -> MutRef<Subject> { value.value.placed }
    public static func derefLent(_ value: MutRef<Rc<Subject>>) throws(Panic) -> MutRef<Subject> { value.value.placed }
}

extension Ref.Deref {
    public static func derefLent(_ value: MutRef<Ref<Element>>) throws(Panic) -> MutRef<Element> { value.value.placed }
}

extension RefMut.Deref {
    public static func derefLent(_ value: MutRef<RefMut<Element>>) throws(Panic) -> MutRef<Element> {
        value.value.placed
    }
}

extension MutexGuard.Deref {
    public static func derefLent(_ value: MutRef<MutexGuard<Element>>) throws(Panic) -> MutRef<Element> {
        value.value.placed
    }
}

extension RwLockReadGuard.Deref {
    public static func derefLent(_ value: MutRef<RwLockReadGuard<Element>>) throws(Panic) -> MutRef<Element> {
        value.value.placed
    }
}

extension RwLockWriteGuard.Deref {
    public static func derefLent(_ value: MutRef<RwLockWriteGuard<Element>>) throws(Panic) -> MutRef<Element> {
        value.value.placed
    }
}

extension PeekMut.Deref {
    public static func derefLent(_ value: MutRef<PeekMut<Element>>) throws(Panic) -> MutRef<Element> {
        value.value.placed
    }
}

extension AssertUnwindSafe.Deref {
    /// Its one field lies where it does.
    public static func derefLent(_ value: MutRef<AssertUnwindSafe<HeldValue>>) throws(Panic) -> MutRef<HeldValue> {
        RawPointers.fixed(value.value._0, at: value.placeAddress)
    }
}

extension Cow.Deref {
    public static func derefLent(_ value: MutRef<Cow<Borrow, Owner>>) throws(Panic) -> MutRef<Borrow> {
        try value.value.lent(Owning.self, value.placeAddress)
    }
}

extension Cow.Viewed {
    public static func asRefLent(_ value: MutRef<Cow<Borrow, Owner>>) throws(Panic) -> MutRef<Borrow> {
        try value.value.lent(Owning.self, value.placeAddress)
    }

    public static func borrowLent(_ value: MutRef<Cow<Borrow, Owner>>) throws(Panic) -> MutRef<Borrow> {
        try value.value.lent(Owning.self, value.placeAddress)
    }
}

extension Cow {
    /// What it dereferences to: what it owns as its owner lends it, and what it borrows.
    func lent<Owning: ToOwnedWitness>(_ owning: Owning.Type, _ lying: PlaceAddress?) throws(Panic) -> MutRef<Borrow>
    where Owning.Value == Borrow, Owning.Owned == Owner {
        switch self {
        case .Borrowed(let borrowed): return RawPointers.lent(borrowed)
        case .Owned(let owned): return try Owning.borrowLent(RawPointers.fixed(owned, at: lying))
        }
    }
}

extension OwnedBorrow {
    public static func borrowLent(_ value: MutRef<Owning.Owned>) throws(Panic) -> MutRef<Owning.Value> {
        try Owning.borrowLent(value)
    }
}

extension OwnedClone {
    public static func borrowLent(_ owned: MutRef<Cloning.Value>) throws(Panic) -> MutRef<Cloning.Value> { owned }
}

extension OwnedSlice {
    public static func borrowLent(_ owned: MutRef<Vec<Element>>) throws(Panic) -> MutRef<ArraySlice<Element>> {
        owned.value.lentRow
    }
}

extension OwnedCopies {
    public static func borrowLent(_ owned: MutRef<Vec<Element>>) throws(Panic) -> MutRef<ArraySlice<Element>> {
        owned.value.lentRow
    }
}

extension Vec {
    /// Its elements lent as a slice, laid out as what it grows by says.
    var lentRow: MutRef<ArraySlice<Held>> {
        let row = MutSlice(vector: self)
        guard let element = growth.element else { return row.lent }
        return row.laidOut(ElementRow(element)).lent
    }
}
