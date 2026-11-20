// What a standard iterator is to a bound by `Iterator`, owned or behind a `&mut`: the iterator,
// stepped by its own methods.

/// What a standard iterator of the class `Source` is to a bound by `Iterator`: the iterator,
/// stepped by its own methods, as the class it is. `count` and `last` take it, and drop what it
/// still holds once they are done, and as they panic.
public enum IteratingAs<Item, Source: Iter<Item>>: IteratorWitness {
    public typealias Value = Source

    public static func next(_ iterator: MutRef<Source>) throws(Panic) -> Item? {
        try iterator.value.next()
    }

    public static func sizeHint(_ iterator: Source) throws(Panic) -> SizeHint {
        try iterator.sizeHint()
    }

    public static func nth(_ iterator: MutRef<Source>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nth(index)
    }

    public static func count(_ iterator: Source) throws(Panic) -> Swift.UInt {
        try Panics.withCleanup({ () throws(Panic) in try iterator.count() }) { () throws(Panic) in try iterator.drop() }
    }

    public static func last(_ iterator: Source) throws(Panic) -> Item? {
        try Panics.withCleanup({ () throws(Panic) in try iterator.last() }) { () throws(Panic) in try iterator.drop() }
    }

    public static func count(_ iterator: Source, at location: Location) throws(Panic) -> Swift.UInt {
        try Panics.withCleanup({ () throws(Panic) in try iterator.count(at: location) }) {
            () throws(Panic) in try iterator.drop()
        }
    }

    public static func last(_ iterator: Source, at location: Location) throws(Panic) -> Item? {
        try Panics.withCleanup({ () throws(Panic) in try iterator.last(at: location) }) {
            () throws(Panic) in try iterator.drop()
        }
    }
    public static func fold<Accumulated>(
        _ iterator: Source, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Panics.withCleanup({ () throws(Panic) -> Accumulated in
            try iterator.fold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Accumulated in
                try folder.call(accumulated, item)
            }
        }) { () throws(Panic) in
            try iterator.drop()
        }
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Source>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.value.tryFold(initial, folder)
    }

    public static func forEach(_ iterator: Source, _ visitor: Owning<Item, Void>) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in
            try iterator.forEach { (item: Item) throws(Panic) in try visitor.call(item) }
        }) { () throws(Panic) in
            try iterator.drop()
        }
    }

    public static func forEach(
        _ iterator: Source, _ visitor: Owning<Item, Void>, at location: Location
    ) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in
            try iterator.forEach({ (item: Item) throws(Panic) in try visitor.call(item) }, at: location)
        }) { () throws(Panic) in
            try iterator.drop()
        }
    }


    public static func any(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try iterator.value.any(predicate)
    }

    public static func tryFind<Stop>(
        _ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try iterator.value.tryFind(predicate)
    }

    public static func tryReduce<Stop>(
        _ iterator: MutRef<Source>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try iterator.value.tryReduce(reducer)
    }

    public static func all(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try iterator.value.all(predicate)
    }

    public static func find(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Item?
    {
        try iterator.value.find(predicate)
    }

    public static func position(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    {
        try iterator.value.position(predicate)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Source>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    {
        try iterator.value.findMap(mapper)
    }

    public static func reduce(_ iterator: Source, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic)
        -> Item?
    {
        try Panics.withCleanup({ () throws(Panic) -> Item? in try iterator.reduce(reducer) }) {
            () throws(Panic) in try iterator.drop()
        }
    }

    public static func maxBy(_ iterator: Source, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Panics.withCleanup({ () throws(Panic) -> Item? in try iterator.maxBy(compare) }) {
            () throws(Panic) in try iterator.drop()
        }
    }

    public static func minBy(_ iterator: Source, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Panics.withCleanup({ () throws(Panic) -> Item? in try iterator.minBy(compare) }) {
            () throws(Panic) in try iterator.drop()
        }
    }

    public static func _dropValue(_ iterator: Source) throws(Panic) {
        try iterator.drop()
    }
}

/// What a `&mut` of a standard iterator of the class `Source` is to a bound by `Iterator`, Rust's
/// `impl Iterator for &mut I`: `count` and `last` step the iterator it borrows, dropping what they
/// pass over, and leave it to its owner.
public enum IteratingThrough<Item, Source: Iter<Item>>: IteratorWitness {
    public typealias Value = Source

    public static func next(_ iterator: MutRef<Source>) throws(Panic) -> Item? {
        try iterator.value.next()
    }

    public static func sizeHint(_ iterator: Source) throws(Panic) -> SizeHint {
        try iterator.sizeHint()
    }

    public static func nth(_ iterator: MutRef<Source>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nth(index)
    }

    public static func count(_ iterator: Source) throws(Panic) -> Swift.UInt {
        try iterator.byRef().count()
    }

    public static func last(_ iterator: Source) throws(Panic) -> Item? {
        try iterator.byRef().last()
    }
    public static func fold<Accumulated>(
        _ iterator: Source, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        folded(try iterator.tryFold(initial) {
            (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder.call(accumulated, item))
        })
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Source>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try iterator.value.tryFold(initial, folder)
    }

    public static func forEach(_ iterator: Source, _ visitor: Owning<Item, Void>) throws(Panic) {
        _ = try fold(iterator, (), Owning({ (_: Void, item: Item) throws(Panic) -> Void in
            try visitor.call(item)
        }, drop: nil))
    }

    public static func any(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try iterator.value.any(predicate)
    }

    public static func tryFind<Stop>(
        _ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try iterator.value.tryFind(predicate)
    }

    public static func tryReduce<Stop>(
        _ iterator: MutRef<Source>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try iterator.value.tryReduce(reducer)
    }

    public static func all(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try iterator.value.all(predicate)
    }

    public static func find(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Item?
    {
        try iterator.value.find(predicate)
    }

    public static func position(_ iterator: MutRef<Source>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    {
        try iterator.value.position(predicate)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Source>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    {
        try iterator.value.findMap(mapper)
    }

    public static func reduce(_ iterator: Source, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic)
        -> Item?
    {
        try iterator.byRef().reduce(reducer)
    }

    public static func maxBy(_ iterator: Source, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try iterator.byRef().maxBy(compare)
    }

    public static func minBy(_ iterator: Source, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try iterator.byRef().minBy(compare)
    }

    /// A borrow drops nothing of the iterator it borrows.
    public static func _dropValue(_ iterator: Source) throws(Panic) {}
}
