// The witnesses of an iterator's `DoubleEndedIterator` and `ExactSizeIterator` that the recasting
// witness of `Iterator` hands the witness it forwards to (`RecastingIterators.swift`): each the one
// it is handed, of the iterator and its items as the other side holds them, read at the iterator
// and the items of `Impl`, that impl of `Iterator`, which the recasters make the other side's.

/// `Source`'s `DoubleEndedIterator`, of an iterator and items held as other types, at the iterator
/// whose impl of `Iterator` is `Impl`: the iterator lent made by `ValueRecaster` for each call, each
/// item `Source` gives made back by `ItemRecaster`, and each closure handed one made by it.
public enum RecastingDoubleEndedItems<
    Source: DoubleEndedIteratorWitness, Impl: IteratorWitness, ValueRecaster: Recaster,
    ItemRecaster: Recaster
>: DoubleEndedIteratorWitness
where
    ValueRecaster.Held == Impl.Value, ValueRecaster.Target == Source.Value,
    ItemRecaster.Held == Impl.Item, ItemRecaster.Target == Source.Bound0.Item
{
    public typealias Value = Impl.Value
    public typealias Bound0 = Impl

    public static func owns(_ method: OwnedProvided) -> Swift.Bool { Source.owns(method) }

    public static func advanceBackBy(
        _ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location
    ) throws(Panic) -> RustResult<(), Swift.UInt> {
        try param0.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.advanceBackBy(lent, param1, caller)
        }
    }

    public static func rfind(
        _ param0: MutRef<Value>, _ param1: Owning<Impl.Item, Location, Location, Swift.Bool>,
        _ caller: Location
    ) throws(Panic) -> Impl.Item? {
        let predicate = param1.adapted { (owning: Owning<Impl.Item, Location, Location, Swift.Bool>) in
            { (item: Source.Bound0.Item, first: Location, second: Location) throws(Panic) -> Swift.Bool in
                try owning.call(ItemRecaster.back(item), first, second)
            }
        }
        return try param0.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.rfind(lent, predicate, caller)
        }.map(ItemRecaster.back)
    }

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Impl.Item? {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.nextBack(lent)
        }.map(ItemRecaster.back)
    }

    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Impl.Item? {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.nextBack(lent, at: location)
        }.map(ItemRecaster.back)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Impl.Item? {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.nthBack(lent, index)
        }.map(ItemRecaster.back)
    }

    public static func nthBack(
        _ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location
    ) throws(Panic) -> Impl.Item? {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.nthBack(lent, index, at: location)
        }.map(ItemRecaster.back)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Source.rfold(ValueRecaster.made(iterator), initial, folded(folder))
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        try Source.rfold(ValueRecaster.made(iterator), initial, folded(folder), at: location)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.tryRfold(lent, initial) { (accumulated: Accumulated, item: Source.Bound0.Item) throws(Panic) in
                try folder(accumulated, ItemRecaster.back(item))
            }
        }
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.lent(ValueRecaster.made, ValueRecaster.back) { (lent: MutRef<Source.Value>) throws(Panic) in
            try Source.tryRfold(
                lent, initial,
                { (accumulated: Accumulated, item: Source.Bound0.Item) throws(Panic) in
                    try folder(accumulated, ItemRecaster.back(item))
                }, at: location)
        }
    }

    /// `folder`, of `Impl`'s items, as one of `Source`'s, made again as it is.
    static func folded<Accumulated>(
        _ folder: Owning<Accumulated, Impl.Item, Accumulated>
    ) -> Owning<Accumulated, Source.Bound0.Item, Accumulated> {
        folder.adapted { (owning: Owning<Accumulated, Impl.Item, Accumulated>) in
            { (accumulated: Accumulated, item: Source.Bound0.Item) throws(Panic) -> Accumulated in
                try owning.call(accumulated, ItemRecaster.back(item))
            }
        }
    }
}

/// `Source`'s `ExactSizeIterator`, of an iterator held as another type, at the iterator whose impl
/// of `Iterator` is `Impl`, made by `ValueRecaster` for each call.
public enum RecastingExactSizeItems<
    Source: ExactSizeIteratorWitness, Impl: IteratorWitness, ValueRecaster: Recaster,
    ItemRecaster: Recaster
>: ExactSizeIteratorWitness
where ValueRecaster.Held == Impl.Value, ValueRecaster.Target == Source.Value {
    public typealias Value = Impl.Value
    public typealias Bound0 = Impl

    public static func owns(_ method: OwnedProvided) -> Swift.Bool { Source.owns(method) }

    public static func isEmpty(_ param0: Value, _ caller: Location) throws(Panic) -> Swift.Bool {
        try Source.isEmpty(ValueRecaster.made(param0), caller)
    }

    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Source.len(ValueRecaster.made(iterator))
    }

    public static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Source.len(ValueRecaster.made(iterator), at: location)
    }
}
