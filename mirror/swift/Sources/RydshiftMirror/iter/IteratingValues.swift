// What a standard iterator is to a bound by `Iterator` where generic code holds it as a value of
// its own, as it holds a range of what the runtime steps as its ends: stepped as the runtime's
// iterator made of that value, whatever stepping it leaves written back to the place it is in.

/// A value generic code holds of a standard iterator, and the runtime's iterator that steps it.
public protocol IteratorValue {
    associatedtype Value
    associatedtype Item
    associatedtype Source: Iter<Item>
    static func iterator(_ value: Value) -> Source
    static func value(_ iterator: Source) -> Value
}

/// What the iterator `Valued` makes of a value is to a bound by `Iterator`: each method its own.
public enum IteratingValue<Valued: IteratorValue>: IteratorWitness {
    public typealias Value = Valued.Value
    public typealias Item = Valued.Item
    typealias Through = IteratingAs<Item, Valued.Source>

    /// What `step` gives of the iterator made of what `place` holds, which then holds what stepping
    /// it left, as it does where `step` panics.
    static func stepped<Result>(
        _ place: MutRef<Value>, _ step: (MutRef<Valued.Source>) throws(Panic) -> Result
    ) throws(Panic) -> Result {
        var source = Valued.iterator(place.value)
        defer { place.value = Valued.value(source) }
        return try step(MutRef(get: { source }, set: { (written: Valued.Source) in source = written }))
    }

    public static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item? {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.next(held) }
    }

    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        try Through.sizeHint(Valued.iterator(iterator))
    }

    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.nth(held, index) }
    }

    public static func count(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Through.count(Valued.iterator(iterator))
    }

    public static func last(_ iterator: Value) throws(Panic) -> Item? {
        try Through.last(Valued.iterator(iterator))
    }

    public static func count(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try Through.count(Valued.iterator(iterator), at: location)
    }

    public static func last(_ iterator: Value, at location: Location) throws(Panic) -> Item? {
        try Through.last(Valued.iterator(iterator), at: location)
    }

    public static func fold<Accumulated>(
        _ iterator: Value, _ initial: Accumulated, _ folder: Owning<Accumulated, Item, Accumulated>
    ) throws(Panic) -> Accumulated {
        try Through.fold(Valued.iterator(iterator), initial, folder)
    }

    public static func tryFold<Accumulated, Stop>(
        _ iterator: MutRef<Value>, _ initial: Accumulated,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in
            try Through.tryFold(held, initial, folder)
        }
    }

    public static func forEach(_ iterator: Value, _ visitor: Owning<Item, Void>) throws(Panic) {
        try Through.forEach(Valued.iterator(iterator), visitor)
    }

    public static func forEach(
        _ iterator: Value, _ visitor: Owning<Item, Void>, at location: Location
    ) throws(Panic) {
        try Through.forEach(Valued.iterator(iterator), visitor, at: location)
    }

    public static func any(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.any(held, predicate) }
    }

    public static func tryFind<Stop>(
        _ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.tryFind(held, predicate) }
    }

    public static func tryReduce<Stop>(
        _ iterator: MutRef<Value>, _ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>
    ) throws(Panic) -> Flow<Item?, Stop> {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.tryReduce(held, reducer) }
    }

    public static func all(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic)
        -> Swift.Bool
    {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.all(held, predicate) }
    }

    public static func find(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Item?
    {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.find(held, predicate) }
    }

    public static func position(_ iterator: MutRef<Value>, _ predicate: (Item) throws(Panic) -> Swift.Bool)
        throws(Panic) -> Swift.UInt?
    {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.position(held, predicate) }
    }

    public static func findMap<Mapped>(_ iterator: MutRef<Value>, _ mapper: (Item) throws(Panic) -> Mapped?)
        throws(Panic) -> Mapped?
    {
        try stepped(iterator) { (held: MutRef<Valued.Source>) throws(Panic) in try Through.findMap(held, mapper) }
    }

    public static func reduce(_ iterator: Value, _ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic)
        -> Item?
    {
        try Through.reduce(Valued.iterator(iterator), reducer)
    }

    public static func maxBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Through.maxBy(Valued.iterator(iterator), compare)
    }

    public static func minBy(_ iterator: Value, _ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic)
        -> Item?
    {
        try Through.minBy(Valued.iterator(iterator), compare)
    }

    public static func _dropValue(_ iterator: Value) throws(Panic) {
        try Through._dropValue(Valued.iterator(iterator))
    }
}

extension ValueRange where Element: RustStep {
    /// A range of what the runtime steps, stepped as its `RustRange`.
    public enum Steps: IteratorValue {
        public typealias Value = ValueRange<Element>
        public typealias Item = Element
        public typealias Source = RustRange<Element>

        public static func iterator(_ value: ValueRange<Element>) -> RustRange<Element> { RustRange(valued: value) }
        public static func value(_ iterator: RustRange<Element>) -> ValueRange<Element> { iterator.valued() }
    }
}

extension ValueRangeInclusive where Element: RustStep {
    /// An inclusive range of what the runtime steps, stepped as its `RustRangeInclusive`.
    public enum Steps: IteratorValue {
        public typealias Value = ValueRangeInclusive<Element>
        public typealias Item = Element
        public typealias Source = RustRangeInclusive<Element>

        public static func iterator(_ value: ValueRangeInclusive<Element>) -> RustRangeInclusive<Element> {
            RustRangeInclusive(valued: value)
        }

        public static func value(_ iterator: RustRangeInclusive<Element>) -> ValueRangeInclusive<Element> {
            iterator.valued()
        }
    }
}

extension ValueRangeFrom where Element: RustStep {
    /// An unbounded range of what the runtime steps, stepped as its `RustRangeFrom`, which panics
    /// where a step overflows.
    public enum StepsChecked: IteratorValue {
        public typealias Value = ValueRangeFrom<Element>
        public typealias Item = Element
        public typealias Source = RustRangeFrom<Element>

        public static func iterator(_ value: ValueRangeFrom<Element>) -> RustRangeFrom<Element> {
            RustRangeFrom(valued: value, .checked)
        }

        public static func value(_ iterator: RustRangeFrom<Element>) -> ValueRangeFrom<Element> { iterator.valued() }
    }

    /// The same, wrapping where a step overflows.
    public enum StepsWrapping: IteratorValue {
        public typealias Value = ValueRangeFrom<Element>
        public typealias Item = Element
        public typealias Source = RustRangeFrom<Element>

        public static func iterator(_ value: ValueRangeFrom<Element>) -> RustRangeFrom<Element> {
            RustRangeFrom(valued: value, .wrapping)
        }

        public static func value(_ iterator: RustRangeFrom<Element>) -> ValueRangeFrom<Element> { iterator.valued() }
    }
}
