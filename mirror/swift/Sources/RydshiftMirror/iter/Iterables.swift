// `IntoIterator` as a witness, the standard library's impls of it, and the iterators the
// standard library's adapters hold that generic code hands them: one a bound steps, owned and
// dropped with what drops it.

/// `IntoIterator` of `Value`: what `into_iter` makes, `IntoIter`, is stepped by `IntoIterBound0`,
/// its impl of `Iterator`, gives `Item`s, and is dropped by `_dropIntoIter`, which generic code
/// that owns one drops it with.
public protocol IntoIteratorWitness {
    associatedtype Value
    associatedtype Item
    associatedtype IntoIter
    associatedtype IntoIterBound0: IteratorWitness
        where IntoIterBound0.Value == IntoIter, IntoIterBound0.Item == Item
    static func intoIter(_ value: Value) throws(Panic) -> IntoIter
    static func _dropIntoIter(_ iterator: IntoIter) throws(Panic)
    /// Drops an iterable taken by value and never made into its iterator, which generic code
    /// over the bound drops through it: what that iterator would own.
    static func _dropValue(_ iterable: Value) throws(Panic)
}

/// The glue of an iterable generic code takes by value, which drops through its bound's witness.
public enum IntoIteratedGlue<Witness: IntoIteratorWitness>: DropGlue {
    public static func drop(_ value: Witness.Value) throws(Panic) {
        try Witness._dropValue(value)
    }
}

/// The glue of the iterator an iterable witness makes.
public enum IntoIteratorGlue<Witness: IntoIteratorWitness>: DropGlue {
    public static func drop(_ value: Witness.IntoIter) throws(Panic) {
        try Witness._dropIntoIter(value)
    }
}

/// What `into_iter` makes of a collection of the standard library's is one of the runtime's
/// iterators, which drops what it still holds.
extension IntoIteratorWitness where IntoIter: Iter<Item> {
    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) { try iterator.drop() }
}

/// `impl<I: Iterator> IntoIterator for I` of a standard iterator: the iterator itself, stepped by
/// `Stepping`, and dropped by its own `drop`.
public enum Iterable<Stepping: IteratorWitness>: IntoIteratorWitness
where Stepping.Value: Iter<Stepping.Item> {
    public typealias Value = Stepping.Value
    public typealias Item = Stepping.Item
    public typealias IntoIter = Stepping.Value
    public typealias IntoIterBound0 = Stepping

    @inlinable
    public static func intoIter(_ value: Stepping.Value) throws(Panic) -> Stepping.Value { value }

    public static func _dropIntoIter(_ iterator: Stepping.Value) throws(Panic) { try iterator.drop() }

    public static func _dropValue(_ iterable: Stepping.Value) throws(Panic) { try iterable.drop() }
}

/// `impl<I: Iterator> IntoIterator for I` of an iterator of the program's, or one a bound hands
/// in: the iterator itself, stepped by its impl, `Stepping`, and dropped by its glue, `Glue`.
public enum GluedIterable<Stepping: IteratorWitness, Glue: DropGlue>: IntoIteratorWitness
where Glue.Value == Stepping.Value {
    public typealias Value = Stepping.Value
    public typealias Item = Stepping.Item
    public typealias IntoIter = Stepping.Value
    public typealias IntoIterBound0 = Stepping

    @inlinable
    public static func intoIter(_ value: Stepping.Value) throws(Panic) -> Stepping.Value { value }

    public static func _dropIntoIter(_ iterator: Stepping.Value) throws(Panic) { try Glue.drop(iterator) }

    public static func _dropValue(_ iterable: Stepping.Value) throws(Panic) { try Glue.drop(iterable) }
}

extension Vec {
    /// `IntoIterator` of a vector: its elements given up, which the standard library reads one
    /// after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Elements<T> {
            Elements(value.elements, .sequential)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: Vec<T>) throws(Panic) {}
    }

    /// `IntoIterator` of a vector of `Copy` elements, which the standard library may read by
    /// position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Elements<T> {
            Elements(value.elements, .positional)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: Vec<T>) throws(Panic) {}
    }

    /// `IntoIterator` of a vector whose elements have glue: what remains is dropped when its
    /// `IntoIter` is dropped by generic code.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Elements<T> {
            Elements(value.elements, .sequential).dropping { (element: T) throws(Panic) in
                try Glue.drop(element)
            }
        }

        /// Each element, in order, as the vector's drop drops them.
        public static func _dropValue(_ iterable: Vec<T>) throws(Panic) {
            try Panics.dropAll(iterable.elements, Glue.drop)
        }
    }
}

extension Arrays {
    /// `IntoIterator` of an array: its elements given up, read one after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: [T]) throws(Panic) -> Elements<T> {
            Elements(value, .sequential)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: [T]) throws(Panic) {}
    }

    /// `IntoIterator` of an array of `Copy` elements, read by position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: [T]) throws(Panic) -> Elements<T> {
            Elements(value, .positional)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: [T]) throws(Panic) {}
    }

    /// `IntoIterator` of an array whose elements have glue: what remains is dropped when its
    /// `IntoIter` is dropped by generic code.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: [T]) throws(Panic) -> Elements<T> {
            Elements(value, .sequential).dropping { (element: T) throws(Panic) in
                try Glue.drop(element)
            }
        }

        /// Each element, in order, as the array's drop drops them.
        public static func _dropValue(_ iterable: [T]) throws(Panic) {
            try Panics.dropAll(iterable, Glue.drop)
        }
    }
}

/// An iterator of the program's, or one a bound hands in, that an adapter of the standard library
/// owns: stepped by its impl, and dropped by `dropIterator` as the adapter drops, unless `count`
/// or `last` of its impl took it, which drop it themselves.
public final class SteppedOwning<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value
    let dropIterator: (Witness.Value) throws(Panic) -> Void
    /// Whether `count` or `last` took the iterator.
    var taken = false

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    override var programIterator: Any? { iterator }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override func dropImpl() throws(Panic) {
        guard !taken else { return }
        try dropIterator(iterator)
    }

    // The impl's own provided consumers, which its witness gives Rust's defaults of.
    override func ownTryForEachImpl<Stop>(_ visitor: (Witness.Item) throws(Panic) -> Flow<Void, Stop>)
        throws(Panic) -> Flow<Void, Stop>?
    {
        try Witness.tryForEach(place, visitor)
    }
    override func ownTryFindImpl<Stop>(_ predicate: (Witness.Item) throws(Panic) -> Flow<Swift.Bool, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        try Witness.tryFind(place, predicate)
    }
    override func ownTryReduceImpl<Stop>(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Flow<Witness.Item, Stop>)
        throws(Panic) -> Flow<Witness.Item?, Stop>?
    {
        try Witness.tryReduce(place, reducer)
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.any(place, predicate)
    }
    override func ownAnyImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.any(place, predicate, at: location)
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? {
        try Witness.all(place, predicate)
    }
    override func ownAllImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try Witness.all(place, predicate, at: location)
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Witness.Item?? {
        .some(try Witness.find(place, predicate))
    }
    override func ownFindImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Witness.Item?? {
        .some(try Witness.find(place, predicate, at: location))
    }
    override func ownPositionImpl(_ predicate: (Witness.Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? {
        .some(try Witness.position(place, predicate))
    }
    override func ownFindMapImpl<Mapped>(_ mapper: (Witness.Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? {
        .some(try Witness.findMap(place, mapper))
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item) throws(Panic) -> Witness.Item?? {
        taken = true
        return .some(try Witness.reduce(iterator, reducer))
    }
    override func ownReduceImpl(_ reducer: (Witness.Item, Witness.Item) throws(Panic) -> Witness.Item, at location: Location) throws(Panic) -> Witness.Item?? {
        taken = true
        return .some(try Witness.reduce(iterator, reducer, at: location))
    }
    override func ownMaxByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        taken = true
        return .some(try Witness.maxBy(iterator, compare))
    }
    override func ownMinByImpl(_ compare: (Witness.Item, Witness.Item) throws(Panic) -> Ordering) throws(Panic) -> Witness.Item?? {
        taken = true
        return .some(try Witness.minBy(iterator, compare))
    }

    override func nextImpl() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.sizeHint(iterator, at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }

    override func countImpl() throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.count(iterator)
    }

    override func lastImpl() throws(Panic) -> Witness.Item? {
        taken = true
        return try Witness.last(iterator)
    }

    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.count(iterator, at: location)
    }

    override func lastImpl(at location: Location) throws(Panic) -> Witness.Item? {
        taken = true
        return try Witness.last(iterator, at: location)
    }
    override func foldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.fold(iterator, initial, Owning(escaped, drop: nil), at: location)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder, at: location)
    }

    override func forEachImpl(_ visitor: (Witness.Item) throws(Panic) -> Void) throws(Panic) {
        taken = true
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}
