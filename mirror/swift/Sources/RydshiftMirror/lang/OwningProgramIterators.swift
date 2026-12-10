// The iterator traits of a value of the program's that a function generic code holds was made
// of, and what extends it or makes an iterator of it: each the value's own impl, stepping the
// place the holder holds it in (`ProgramHolder.swift`).

/// The `Iterator` of the program's value a function generic code holds was made of, or of the
/// iterator such a value makes: each member the impl's, stepping the impl's own value `Access`
/// reaches, and each item crossing to generic code as `ItemSide` says, made of the iterator.
public struct ProgramIterator<Own: IteratorWitness, Access: ProgramAccess, ItemSide: ProgramSide>: IteratorWitness
    where Access.Own == Own.Value, ItemSide.Own == Own.Item, ItemSide.Holder == Access.Value
{
    public typealias Value = Access.Value
    public typealias Item = ItemSide.Seen

    static func seen(_ item: Own.Item?, _ holder: Value) -> Item? {
        item.map { (item: Own.Item) -> Item in ItemSide.seen(item, from: holder) }
    }

    static func seen<Stop>(_ flow: Flow<Own.Item?, Stop>, _ holder: Value) -> Flow<Item?, Stop> {
        switch flow {
        case .proceed(let item): .proceed(seen(item, holder))
        case .stop(let stop): .stop(stop)
        }
    }

    /// What the impl folds with of what generic code folds with: each item crossed first.
    static func folding<Accumulated>(_ folder: Owning<Accumulated, Item, Accumulated>, _ holder: Value)
        -> Owning<Accumulated, Own.Item, Accumulated>
    {
        Owning(
            { (accumulated: Accumulated, item: Own.Item) throws(Panic) -> Accumulated in
                try folder.call(accumulated, ItemSide.seen(item, from: holder))
            }, drop: { () throws(Panic) in try folder.drop() })
    }

    static func visiting(_ visitor: Owning<Item, Void>, _ holder: Value) -> Owning<Own.Item, Void> {
        Owning(
            { (item: Own.Item) throws(Panic) in try visitor.call(ItemSide.seen(item, from: holder)) },
            drop: { () throws(Panic) in try visitor.drop() })
    }

    static func reducing(_ reducer: @escaping (Item, Item) throws(Panic) -> Item, _ holder: Value)
        -> (Own.Item, Own.Item) throws(Panic) -> Own.Item
    {
        { (first: Own.Item, second: Own.Item) throws(Panic) -> Own.Item in
            ItemSide.own(try reducer(ItemSide.seen(first, from: holder), ItemSide.seen(second, from: holder)))
        }
    }

    static func comparing(_ compare: @escaping (Item, Item) throws(Panic) -> Ordering, _ holder: Value)
        -> (Own.Item, Own.Item) throws(Panic) -> Ordering
    {
        { (first: Own.Item, second: Own.Item) throws(Panic) -> Ordering in
            try compare(ItemSide.seen(first, from: holder), ItemSide.seen(second, from: holder))
        }
    }

    public static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item? {
        let holder = iterator.value
        return seen(try Own.next(Access.place(iterator)), holder)
    }

    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        try Own.sizeHint(Access.value(iterator))
    }

    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item? {
        let holder = iterator.value
        return seen(try Own.nth(Access.place(iterator), index), holder)
    }

    public static func count(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Own.count(Access.value(iterator))
    }

    public static func last(_ iterator: Value) throws(Panic) -> Item? {
        seen(try Own.last(Access.value(iterator)), iterator)
    }

    public static func count(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Own.count(Access.value(iterator), at: location)
    }

    public static func last(_ iterator: Value, at location: Location) throws(Panic) -> Item? {
        seen(try Own.last(Access.value(iterator), at: location), iterator)
    }

    public static func fold<Accumulated>(_ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>) throws(Panic) -> Accumulated {
        try Own.fold(Access.value(iterator), initial, folding(folder, iterator))
    }

    public static func tryFold<Accumulated, Stop>(_ iterator: MutRef<Value>, _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        let holder = iterator.value
        return try withoutActuallyEscaping(folder) { (folder) throws(Panic) in
            try Own.tryFold(Access.place(iterator), initial) { (accumulated: Accumulated, item: Own.Item) throws(Panic) in
                try folder(accumulated, ItemSide.seen(item, from: holder))
            }
        }
    }

    public static func fold<Accumulated>(_ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>, at location: Location) throws(Panic) -> Accumulated {
        try Own.fold(Access.value(iterator), initial, folding(folder, iterator), at: location)
    }

    public static func tryFold<Accumulated, Stop>(_ iterator: MutRef<Value>, _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location) throws(Panic) -> Flow<Accumulated, Stop> {
        let holder = iterator.value
        return try withoutActuallyEscaping(folder) { (folder) throws(Panic) in
            try Own.tryFold(Access.place(iterator), initial, { (accumulated: Accumulated, item: Own.Item) throws(Panic) in
                try folder(accumulated, ItemSide.seen(item, from: holder))
            }, at: location)
        }
    }

    public static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>) throws(Panic) {
        try Own.forEach(Access.value(iterator), visiting(visitor, iterator))
    }

    public static func tryForEach<Stop>(_ iterator: MutRef<Value>, _ visitor: (Item) throws(Panic) -> Flow<Void, Stop>) throws(Panic) -> Flow<Void, Stop> {
        let holder = iterator.value
        return try withoutActuallyEscaping(visitor) { (visitor) throws(Panic) in
            try Own.tryForEach(Access.place(iterator)) { (item: Own.Item) throws(Panic) in
                try visitor(ItemSide.seen(item, from: holder))
            }
        }
    }

    public static func tryFind<Stop>(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic) -> Flow<Item?, Stop> {
        let holder = iterator.value
        let found = try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.tryFind(Access.place(iterator)) { (item: Own.Item) throws(Panic) in
                try predicate(ItemSide.seen(item, from: holder))
            }
        }
        return seen(found, holder)
    }

    public static func tryReduce<Stop>(_ iterator: MutRef<Value>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic) -> Flow<Item?, Stop> {
        let holder = iterator.value
        let reduced = try withoutActuallyEscaping(reducer) { (reducer) throws(Panic) in
            try Own.tryReduce(Access.place(iterator)) { (first: Own.Item, second: Own.Item) throws(Panic) -> Flow<Own.Item, Stop> in
                switch try reducer(ItemSide.seen(first, from: holder), ItemSide.seen(second, from: holder)) {
                case .proceed(let item): .proceed(ItemSide.own(item))
                case .stop(let stop): .stop(stop)
                }
            }
        }
        return seen(reduced, holder)
    }

    public static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        let holder = iterator.value
        return try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.any(Access.place(iterator)) { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }
        }
    }

    public static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        let holder = iterator.value
        return try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.all(Access.place(iterator)) { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }
        }
    }

    public static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        let holder = iterator.value
        let found = try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.find(Access.place(iterator)) { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }
        }
        return seen(found, holder)
    }

    public static func position(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt? {
        let holder = iterator.value
        return try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.position(Access.place(iterator)) { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }
        }
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped? {
        let holder = iterator.value
        return try withoutActuallyEscaping(mapper) { (mapper) throws(Panic) in
            try Own.findMap(Access.place(iterator)) { (item: Own.Item) throws(Panic) in try mapper(ItemSide.seen(item, from: holder)) }
        }
    }

    public static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item? {
        let reduced = try withoutActuallyEscaping(reducer) { (reducer) throws(Panic) in
            try Own.reduce(Access.value(iterator), reducing(reducer, iterator))
        }
        return seen(reduced, iterator)
    }

    public static func next(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Item? {
        let holder = iterator.value
        return seen(try Own.next(Access.place(iterator), at: location), holder)
    }

    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        let holder = iterator.value
        return seen(try Own.nth(Access.place(iterator), index, at: location), holder)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?, at location: Location) throws(Panic) -> Mapped? {
        let holder = iterator.value
        return try withoutActuallyEscaping(mapper) { (mapper) throws(Panic) in
            try Own.findMap(Access.place(iterator), { (item: Own.Item) throws(Panic) in try mapper(ItemSide.seen(item, from: holder)) }, at: location)
        }
    }

    public static func sizeHint(_ iterator: Value, at location: Location) throws(Panic) -> SizeHint {
        try Own.sizeHint(Access.value(iterator), at: location)
    }

    public static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>, at location: Location) throws(Panic) {
        try Own.forEach(Access.value(iterator), visiting(visitor, iterator), at: location)
    }

    public static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        let holder = iterator.value
        return try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.any(Access.place(iterator), { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }, at: location)
        }
    }

    public static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item? {
        let holder = iterator.value
        let found = try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.find(Access.place(iterator), { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }, at: location)
        }
        return seen(found, holder)
    }

    public static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
        let holder = iterator.value
        return try withoutActuallyEscaping(predicate) { (predicate) throws(Panic) in
            try Own.all(Access.place(iterator), { (item: Own.Item) throws(Panic) in try predicate(ItemSide.seen(item, from: holder)) }, at: location)
        }
    }

    public static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item? {
        let reduced = try withoutActuallyEscaping(reducer) { (reducer) throws(Panic) in
            try Own.reduce(Access.value(iterator), reducing(reducer, iterator), at: location)
        }
        return seen(reduced, iterator)
    }

    public static func maxBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        let found = try withoutActuallyEscaping(compare) { (compare) throws(Panic) in
            try Own.maxBy(Access.value(iterator), comparing(compare, iterator))
        }
        return seen(found, iterator)
    }

    public static func minBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item? {
        let found = try withoutActuallyEscaping(compare) { (compare) throws(Panic) in
            try Own.minBy(Access.value(iterator), comparing(compare, iterator))
        }
        return seen(found, iterator)
    }

    public static func _dropValue(_ iterator: Value) throws(Panic) {
        try Own._dropValue(Access.value(iterator))
    }
}

/// The `DoubleEndedIterator` of the program's value a function generic code holds was made of, or
/// of the iterator such a value makes, each item crossing as its `Iterator`'s do.
public struct ProgramDoubleEndedIterator<Own: DoubleEndedIteratorWitness, Access: ProgramAccess, ItemSide: ProgramSide>: DoubleEndedIteratorWitness
    where Access.Own == Own.Bound0.Value, ItemSide.Own == Own.Bound0.Item, ItemSide.Holder == Access.Value
{
    public typealias Value = Access.Value
    public typealias Bound0 = ProgramIterator<Own.Bound0, Access, ItemSide>

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Bound0.Item? {
        let holder = iterator.value
        return Bound0.seen(try Own.nextBack(Access.place(iterator)), holder)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        let holder = iterator.value
        return Bound0.seen(try Own.nthBack(Access.place(iterator), index), holder)
    }

    public static func rfold<Accumulated>(_ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>) throws(Panic) -> Accumulated {
        try Own.rfold(Access.value(iterator), initial, Bound0.folding(folder, iterator))
    }

    public static func tryRfold<Accumulated, Stop>(_ iterator: MutRef<Value>, _ initial: Accumulated, _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>) throws(Panic) -> Flow<Accumulated, Stop> {
        let holder = iterator.value
        return try withoutActuallyEscaping(folder) { (folder) throws(Panic) in
            try Own.tryRfold(Access.place(iterator), initial) { (accumulated: Accumulated, item: Own.Bound0.Item) throws(Panic) in
                try folder(accumulated, ItemSide.seen(item, from: holder))
            }
        }
    }

    public static func tryRfold<Accumulated, Stop>(_ iterator: MutRef<Value>, _ initial: Accumulated, _ folder: (Accumulated, Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>, at location: Location) throws(Panic) -> Flow<Accumulated, Stop> {
        let holder = iterator.value
        return try withoutActuallyEscaping(folder) { (folder) throws(Panic) in
            try Own.tryRfold(Access.place(iterator), initial, { (accumulated: Accumulated, item: Own.Bound0.Item) throws(Panic) in
                try folder(accumulated, ItemSide.seen(item, from: holder))
            }, at: location)
        }
    }

    public static func nextBack(_ iterator: MutRef<Value>, at location: Location) throws(Panic) -> Bound0.Item? {
        let holder = iterator.value
        return Bound0.seen(try Own.nextBack(Access.place(iterator), at: location), holder)
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt, at location: Location) throws(Panic) -> Bound0.Item? {
        let holder = iterator.value
        return Bound0.seen(try Own.nthBack(Access.place(iterator), index, at: location), holder)
    }

    public static func rfold<Accumulated>(_ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Bound0.Item, Accumulated>, at location: Location) throws(Panic) -> Accumulated {
        try Own.rfold(Access.value(iterator), initial, Bound0.folding(folder, iterator), at: location)
    }
}

/// The `ExactSizeIterator` of the program's value a function generic code holds was made of, or of
/// the iterator such a value makes.
public struct ProgramExactSizeIterator<Own: ExactSizeIteratorWitness, Access: ProgramAccess, ItemSide: ProgramSide>: ExactSizeIteratorWitness
    where Access.Own == Own.Bound0.Value, ItemSide.Own == Own.Bound0.Item, ItemSide.Holder == Access.Value
{
    public typealias Value = Access.Value
    public typealias Bound0 = ProgramIterator<Own.Bound0, Access, ItemSide>

    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Own.len(Access.value(iterator))
    }

    public static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Own.len(Access.value(iterator), at: location)
    }
}

/// The `Extend` of the program's value a function generic code holds was made of.
public struct ProgramExtend<Own: ExtendWitness, Held: ProgramHolder>: ExtendWitness {
    public typealias Value = Held
    public typealias Item = Own.Item

    public static func extend<Iterable, Witness0: IntoIteratorWitness>(_ value: MutRef<Held>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
        try Own.extend(value.value.programPlace(Own.Value.self), iterable, witness0, at: location)
    }

    public static func extendOne(_ value: MutRef<Held>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location) throws(Panic) {
        try Own.extendOne(value.value.programPlace(Own.Value.self), item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Held>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Own.extendReserve(value.value.programPlace(Own.Value.self), additional, at: location)
    }
}

/// The `IntoIterator` of the program's value a function generic code holds was made of: the
/// impl's own iterator, each item crossing as `ItemSide` says, made by the maker where it is the
/// value's own type, as the holder is gone once the iterator is made.
public struct ProgramIntoIterator<Own: IntoIteratorWitness, Held: ProgramHolder, ItemSide: ProgramSide>: IntoIteratorWitness
    where ItemSide.Own == Own.Item, ItemSide.Holder == Own.IntoIter
{
    public typealias Value = Held
    public typealias Item = ItemSide.Seen
    public typealias IntoIter = Own.IntoIter
    public typealias IntoIterBound0 = ProgramIterator<Own.IntoIterBound0, ProgramDirect<Own.IntoIter>, ItemSide>

    public static func intoIter(_ value: Held) throws(Panic) -> IntoIter {
        try Own.intoIter(value.programValue(Own.Value.self))
    }

    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) {
        try Own._dropIntoIter(iterator)
    }

    public static func _dropValue(_ iterable: Held) throws(Panic) {
        try Own._dropValue(iterable.programValue(Own.Value.self))
    }
}
