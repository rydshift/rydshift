/// `impl Iterator for &mut I` where the `&mut` is the object it borrows, as that of a box is: `Held`
/// is the object's own witness. `next`, `size_hint`, `nth` and `try_fold` are `Held`'s, `fold` its
/// `try_fold`, and the other methods Rust's defaults over them, which drop an item they pass over
/// by `ItemGlue`. A borrow drops nothing it borrows.
public enum LentIterator<Held: IteratorWitness, ItemGlue: DropGlue>: IteratorImplWitness
where ItemGlue.Value == Held.Item {
    public typealias Value = Held.Value
    public typealias Item = Held.Item

    /// The place of the object `iterator`, whose contents another takes where it is.
    static func place(_ iterator: Held.Value) -> MutRef<Held.Value> {
        var held = iterator
        return MutRef(get: { held }, set: { (written: Held.Value) in held = written })
    }

    public static func next(_ iterator: MutRef<Held.Value>) throws(Panic) -> Held.Item? {
        try Held.next(iterator)
    }

    public static func sizeHint(_ iterator: Held.Value) throws(Panic) -> SizeHint {
        try Held.sizeHint(iterator)
    }

    public static func nth(_ iterator: MutRef<Held.Value>, _ index: Swift.UInt) throws(Panic) -> Held.Item? {
        try Held.nth(iterator, index)
    }

    public static func fold<Accumulated>(
        _ iterator: Held.Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Held.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        folded(try Held.tryFold(place(iterator), initial) {
            (accumulated: Accumulated, item: Held.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder.call(accumulated, item))
        })
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Held.Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Held.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Held.tryFold(iterator, initial, folder)
    }

    public static func _dropItem(_ item: Held.Item) throws(Panic) {
        try ItemGlue.drop(item)
    }

    public static func _dropValue(_ iterator: Held.Value) throws(Panic) {}
}

/// `impl DoubleEndedIterator for &mut I` of such a borrow: `next_back`, `nth_back` and `try_rfold`
/// are `Held`'s, and `rfold` its `try_rfold`.
public enum LentDoubleEndedIterator<Held: DoubleEndedIteratorWitness, ItemGlue: DropGlue>: DoubleEndedIteratorWitness
where ItemGlue.Value == Held.Bound0.Item {
    public typealias Value = Held.Value
    public typealias Bound0 = LentIterator<Held.Bound0, ItemGlue>

    public static func nextBack(_ iterator: MutRef<Held.Value>) throws(Panic) -> Held.Bound0.Item? {
        try Held.nextBack(iterator)
    }

    public static func nthBack(_ iterator: MutRef<Held.Value>, _ index: Swift.UInt) throws(Panic) -> Held.Bound0.Item? {
        try Held.nthBack(iterator, index)
    }

    public static func rfold<Accumulated>(
        _ iterator: Held.Value, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Held.Bound0.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        folded(try Held.tryRfold(Bound0.place(iterator), initial) {
            (accumulated: Accumulated, item: Held.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder.call(accumulated, item))
        })
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Held.Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Held.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Held.tryRfold(iterator, initial, folder)
    }
}

/// `impl ExactSizeIterator for &mut I` of such a borrow: `len` is `Held`'s.
public enum LentExactSizeIterator<Held: ExactSizeIteratorWitness, ItemGlue: DropGlue>: ExactSizeIteratorWitness
where ItemGlue.Value == Held.Bound0.Item {
    public typealias Value = Held.Value
    public typealias Bound0 = LentIterator<Held.Bound0, ItemGlue>

    public static func len(_ iterator: Held.Value) throws(Panic) -> Swift.UInt {
        try Held.len(iterator)
    }
}
