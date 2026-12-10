// The witnesses of a value generic code holds as `Any`, read at the impl's type: what an erased
// witness hands the impl's requirement where it asks a witness of its own `Self`
// (`ErasedIterators.swift`), each of whose requirements hands `Erased`'s the value as it holds it
// and reads back what it gives.

/// `Erased`'s `DoubleEndedIterator`, of a value it holds as `Any`, at the impl's iterator, whose
/// impl of `Iterator` is `Impl`, of the same items.
public enum RecastDoubleEnded<Erased: DoubleEndedIteratorWitness, Impl: IteratorWitness>: DoubleEndedIteratorWitness
where Erased.Bound0.Item == Impl.Item {
    public typealias Value = Impl.Value
    public typealias Bound0 = Impl

    public static func owns(_ method: OwnedProvided) -> Swift.Bool { Erased.owns(method) }

    public static func advanceBackBy(
        _ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location
    ) throws(Panic) -> RustResult<(), Swift.UInt> {
        try Erased.advanceBackBy(param0.recast(Erased.Value.self), param1, caller)
    }

    public static func rfind(
        _ param0: MutRef<Value>, _ param1: Owning<Impl.Item, Location, Location, Swift.Bool>, _ caller: Location
    ) throws(Panic) -> Impl.Item? {
        try Erased.rfind(param0.recast(Erased.Value.self), param1, caller)
    }

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Impl.Item? {
        try Erased.nextBack(iterator.recast(Erased.Value.self))
    }

    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Impl.Item? {
        try Erased.nextBack(iterator.recast(Erased.Value.self), at: location)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Impl.Item? {
        try Erased.nthBack(iterator.recast(Erased.Value.self), index)
    }

    public static func nthBack(
        _ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location
    ) throws(Panic) -> Impl.Item? {
        try Erased.nthBack(iterator.recast(Erased.Value.self), index, at: location)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Erased.rfold(castOrAbort(iterator, Erased.Value.self, "Erased.Value"), initial, folder)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        try Erased.rfold(castOrAbort(iterator, Erased.Value.self, "Erased.Value"), initial, folder, at: location)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Erased.tryRfold(iterator.recast(Erased.Value.self), initial, folder)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Erased.tryRfold(iterator.recast(Erased.Value.self), initial, folder, at: location)
    }
}

/// `Erased`'s `ExactSizeIterator`, of a value it holds as `Any`, at the impl's iterator, whose
/// impl of `Iterator` is `Impl`.
public enum RecastExactSize<Erased: ExactSizeIteratorWitness, Impl: IteratorWitness>: ExactSizeIteratorWitness {
    public typealias Value = Impl.Value
    public typealias Bound0 = Impl

    public static func owns(_ method: OwnedProvided) -> Swift.Bool { Erased.owns(method) }

    public static func isEmpty(_ param0: Value, _ caller: Location) throws(Panic) -> Swift.Bool {
        try Erased.isEmpty(castOrAbort(param0, Erased.Value.self, "Erased.Value"), caller)
    }

    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Erased.len(castOrAbort(iterator, Erased.Value.self, "Erased.Value"))
    }

    public static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Erased.len(castOrAbort(iterator, Erased.Value.self, "Erased.Value"), at: location)
    }
}

/// `Erased`'s `Clone`, of a value it holds as `Any`, at `Target`, the impl's type.
public enum RecastClone<Erased: CloneWitness, Target>: CloneWitness {
    public typealias Value = Target

    public static func clone(_ value: Target, at location: Location) throws(Panic) -> Target {
        castOrAbort(try Erased.clone(castOrAbort(value, Erased.Value.self, "Erased.Value"), at: location), Target.self, "Target")
    }

    /// The erased witness's `clone_from`, the target written back however it ends.
    public static func cloneFrom(_ value: inout Target, _ source: Target, at location: Location) throws(Panic) {
        var held = castOrAbort(value, Erased.Value.self, "Erased.Value")
        defer { value = castOrAbort(held, Target.self, "Target")}
        try Erased.cloneFrom(&held, castOrAbort(source, Erased.Value.self, "Erased.Value"), at: location)
    }

    public static func cloneFrom(_ value: MutRef<Target>, _ source: Target, at location: Location) throws(Panic) {
        try Erased.cloneFrom(value.recast(Erased.Value.self), castOrAbort(source, Erased.Value.self, "Erased.Value"), at: location)
    }
}

/// `Handed`'s `DoubleEndedIterator`, of items it holds as another type, at the iterator whose impl
/// of `Iterator` is `Impl`, of `Impl`'s items: each item `Handed` gives read as `Impl`'s, and each
/// closure handed one of `Handed`'s items.
public enum RecastDoubleEndedItems<Handed: DoubleEndedIteratorWitness, Impl: IteratorWitness>: DoubleEndedIteratorWitness
where Impl.Value == Handed.Value {
    public typealias Value = Impl.Value
    public typealias Bound0 = Impl

    public static func owns(_ method: OwnedProvided) -> Swift.Bool { Handed.owns(method) }

    public static func advanceBackBy(
        _ param0: MutRef<Value>, _ param1: Swift.UInt, _ caller: Location
    ) throws(Panic) -> RustResult<(), Swift.UInt> {
        try Handed.advanceBackBy(param0, param1, caller)
    }

    public static func rfind(
        _ param0: MutRef<Value>, _ param1: Owning<Impl.Item, Location, Location, Swift.Bool>, _ caller: Location
    ) throws(Panic) -> Impl.Item? {
        try Handed.rfind(param0, recastPredicate(param1, Handed.Bound0.Item.self), caller).map(recastItem)
    }

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Impl.Item? {
        try Handed.nextBack(iterator).map(recastItem)
    }

    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Impl.Item? {
        try Handed.nextBack(iterator, at: location).map(recastItem)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Impl.Item? {
        try Handed.nthBack(iterator, index).map(recastItem)
    }

    public static func nthBack(
        _ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location
    ) throws(Panic) -> Impl.Item? {
        try Handed.nthBack(iterator, index, at: location).map(recastItem)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Handed.rfold(iterator, initial, recastFolder(folder, Handed.Bound0.Item.self))
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Impl.Item, Accumulated>,
        at location: Location
    ) throws(Panic) -> Accumulated {
        try Handed.rfold(iterator, initial, recastFolder(folder, Handed.Bound0.Item.self), at: location)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Handed.tryRfold(iterator, initial) { (accumulated: Accumulated, item: Handed.Bound0.Item) throws(Panic) in
            try folder(accumulated, castOrAbort(item, Impl.Item.self, "Impl.Item"))
        }
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Impl.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Handed.tryRfold(
            iterator, initial,
            { (accumulated: Accumulated, item: Handed.Bound0.Item) throws(Panic) in
                try folder(accumulated, castOrAbort(item, Impl.Item.self, "Impl.Item"))
            }, at: location)
    }

    static func recastItem(_ item: Handed.Bound0.Item) -> Impl.Item {
        castOrAbort(item, Impl.Item.self, "Impl.Item")
    }
}

/// `predicate`, of items held as another type, as one of `Held`, made again as it is.
func recastPredicate<Item, Held>(
    _ predicate: Owning<Item, Location, Location, Swift.Bool>, _ held: Held.Type
) -> Owning<Held, Location, Location, Swift.Bool> {
    predicate.adapted { (owning: Owning<Item, Location, Location, Swift.Bool>) in
        { (item: Held, first: Location, second: Location) throws(Panic) -> Swift.Bool in
            try owning.call(castOrAbort(item, Item.self, "Item"), first, second)
        }
    }
}

/// `folder`, of items held as another type, as one of `Held`, made again as it is.
func recastFolder<Accumulated, Item, Held>(
    _ folder: Owning<Accumulated, Item, Accumulated>, _ held: Held.Type
) -> Owning<Accumulated, Held, Accumulated> {
    folder.adapted { (owning: Owning<Accumulated, Item, Accumulated>) in
        { (accumulated: Accumulated, item: Held) throws(Panic) -> Accumulated in
            try owning.call(accumulated, castOrAbort(item, Item.self, "Item"))
        }
    }
}
