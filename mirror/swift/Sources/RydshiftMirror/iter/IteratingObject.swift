// What a trait object of a trait with `Iterator` as a supertrait is to a bound by `Iterator`: the
// iterator its vtable steps, which the object's namespace makes of it.

/// How a trait object whose trait has `Iterator` as a supertrait is stepped, which its namespace
/// declares: the iterator of the value it was made of, stepped where it is, and the one that owns
/// that value, which drops it once it ends.
public protocol IteratorObjectView {
    associatedtype Value
    associatedtype Item
    static func held(_ object: Value) -> Iter<Item>
    static func owning(_ object: Value) -> Iter<Item>
}

/// The impl of `Iterator` of a trait object whose trait has it as a supertrait, through its vtable:
/// what borrows the object steps the value it was made of in place, and what takes it by value
/// owns that value, as a box of the object does.
public enum IteratingObject<View: IteratorObjectView>: IteratorWitness {
    public typealias Value = View.Value
    public typealias Item = View.Item
    typealias Stepped = IteratingAs<Item, Iter<Item>>

    /// The `&mut` of the iterator that steps the value `object` refers to where it is.
    static func held(_ object: MutRef<Value>) -> MutRef<Iter<Item>> {
        let iterator = View.held(object.value)
        return MutRef(get: { iterator }, set: { _ in })
    }

    public static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item? {
        try Stepped.next(held(iterator))
    }

    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        try View.held(iterator).sizeHint()
    }

    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try Stepped.nth(held(iterator), index)
    }

    public static func count(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Stepped.count(View.owning(iterator))
    }

    public static func last(_ iterator: Value) throws(Panic) -> Item? {
        try Stepped.last(View.owning(iterator))
    }

    public static func count(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Stepped.count(View.owning(iterator), at: location)
    }

    public static func last(_ iterator: Value, at location: Location) throws(Panic) -> Item? {
        try Stepped.last(View.owning(iterator), at: location)
    }

    public static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated,
        _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Stepped.fold(View.owning(iterator), initial, folder)
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Stepped.tryFold(held(iterator), initial, folder)
    }

    public static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>) throws(Panic) {
        try Stepped.forEach(View.owning(iterator), visitor)
    }

    public static func forEach(
        _ iterator: Value, _ visitor: Owning<Item, Void>, at location: Location
    ) throws(Panic) {
        try Stepped.forEach(View.owning(iterator), visitor, at: location)
    }

    public static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try Stepped.any(held(iterator), predicate)
    }

    public static func tryFind<Stop>(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try Stepped.tryFind(held(iterator), predicate)
    }

    public static func tryReduce<Stop>(
        _ iterator: MutRef<Value>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try Stepped.tryReduce(held(iterator), reducer)
    }

    public static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try Stepped.all(held(iterator), predicate)
    }

    public static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Item?
    {
        try Stepped.find(held(iterator), predicate)
    }

    public static func position(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    {
        try Stepped.position(held(iterator), predicate)
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    {
        try Stepped.findMap(held(iterator), mapper)
    }

    public static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic)
        -> Item?
    {
        try Stepped.reduce(View.owning(iterator), reducer)
    }

    public static func maxBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Stepped.maxBy(View.owning(iterator), compare)
    }

    public static func minBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Stepped.minBy(View.owning(iterator), compare)
    }

    public static func _dropValue(_ iterator: Value) throws(Panic) {
        try Stepped._dropValue(View.owning(iterator))
    }
}

/// The impl of `DoubleEndedIterator` of a trait object whose trait has it as a supertrait, through
/// its vtable: the iterator its view gives steps the value from the back as its impl does.
public enum BackIteratingObject<View: IteratorObjectView>: DoubleEndedIteratorWitness {
    public typealias Value = View.Value
    public typealias Bound0 = IteratingObject<View>
    typealias Stepped = BackIteratingAs<View.Item, Iter<View.Item>>

    public static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> View.Item? {
        try Stepped.nextBack(IteratingObject<View>.held(iterator))
    }

    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> View.Item? {
        try Stepped.nthBack(IteratingObject<View>.held(iterator), index)
    }

    public static func rfold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, View.Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Stepped.rfold(View.owning(iterator), initial, folder)
    }

    public static func tryRfold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, View.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Stepped.tryRfold(IteratingObject<View>.held(iterator), initial, folder)
    }
}

/// The impl of `ExactSizeIterator` of a trait object whose trait has it as a supertrait, through
/// its vtable: the length of the iterator its view gives, as the value's impl says it.
public enum ExactIteratingObject<View: IteratorObjectView>: ExactSizeIteratorWitness {
    public typealias Value = View.Value
    public typealias Bound0 = IteratingObject<View>

    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try View.held(iterator).len()
    }
}
