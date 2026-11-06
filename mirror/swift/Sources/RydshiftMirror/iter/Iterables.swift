// `IntoIterator` and `DoubleEndedIterator` as witnesses, the standard library's impls of them, and
// the iterators the standard library's adapters hold that generic code hands them: one a bound
// steps, owned and dropped with what drops it.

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

/// What `into_iter` makes of a collection of the standard library's is one of the runtime's
/// iterators, which drops what it still holds.
extension IntoIteratorWitness where IntoIter: Iter<Item> {
    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) { try iterator.drop() }
}

/// `DoubleEndedIterator` of `Value`, beside `Bound0`, its impl of `Iterator`. A method the impl
/// writes is its own, and any other Rust's default.
public protocol DoubleEndedIteratorWitness {
    associatedtype Value
    associatedtype Bound0: IteratorWitness where Bound0.Value == Value
    static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Bound0.Item?
    static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item?
}

/// Rust's defaults of an impl of the program's, whose impl of `Iterator` drops its items.
extension DoubleEndedIteratorWitness where Bound0: IteratorImplWitness {
    /// `advance_back_by`, then `next_back`: each item it passes over is dropped as it is taken.
    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        var skipped: Swift.UInt = 0
        while skipped < index {
            guard let item = try nextBack(iterator) else { return nil }
            try Bound0._dropItem(item)
            skipped += 1
        }
        return try nextBack(iterator)
    }
}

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
    /// A borrow drops nothing of the iterator it borrows.
    public static func _dropValue(_ iterator: Source) throws(Panic) {}
}

/// What a standard iterator of the class `Source` is to a bound by `DoubleEndedIterator`.
public enum BackIteratingAs<Item, Source: Iter<Item>>: DoubleEndedIteratorWitness {
    public typealias Value = Source
    public typealias Bound0 = IteratingAs<Item, Source>

    public static func nextBack(_ iterator: MutRef<Source>) throws(Panic) -> Item? {
        try iterator.value.nextBack()
    }

    public static func nthBack(_ iterator: MutRef<Source>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nthBack(index)
    }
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

extension Option {
    /// `IntoIterator` of an option: its payload, where it has one.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = T?
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: T?) throws(Panic) -> Elements<T> {
            Elements(optional: value)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: T?) throws(Panic) {}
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

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override public func drop() throws(Panic) {
        guard !taken else { return }
        try dropIterator(iterator)
    }

    override public func next() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }

    override public func count() throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.count(iterator)
    }

    override public func last() throws(Panic) -> Witness.Item? {
        taken = true
        return try Witness.last(iterator)
    }

    override public func count(at location: Location) throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.count(iterator, at: location)
    }

    override public func last(at location: Location) throws(Panic) -> Witness.Item? {
        taken = true
        return try Witness.last(iterator, at: location)
    }
    override public func fold<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.tryFold(place, initial, folder)
    }

    override public func forEach(_ visitor: (Witness.Item) throws(Panic) -> Void) throws(Panic) {
        taken = true
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}

/// A double-ended iterator a bound hands in that an adapter of the standard library owns: stepped
/// from either end by its impls, and dropped by `dropIterator` as the adapter drops, unless
/// `count` or `last` of its impl took it, which drop it themselves.
public final class SteppedBack<Witness: DoubleEndedIteratorWitness>: Iter<Witness.Bound0.Item> {
    var iterator: Witness.Value
    let dropIterator: (Witness.Value) throws(Panic) -> Void
    /// Whether `count` or `last` took the iterator.
    var taken = false

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override public func drop() throws(Panic) {
        guard !taken else { return }
        try dropIterator(iterator)
    }

    override public func next() throws(Panic) -> Witness.Bound0.Item? { try Witness.Bound0.next(place) }
    override public func nextBack() throws(Panic) -> Witness.Bound0.Item? { try Witness.nextBack(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator) }

    override public func count() throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.Bound0.count(iterator)
    }

    override public func last() throws(Panic) -> Witness.Bound0.Item? {
        taken = true
        return try Witness.Bound0.last(iterator)
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.Bound0.nth(place, index)
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index)
    }
    override public func fold<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.Bound0.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.Bound0.tryFold(place, initial, folder)
    }

    override public func forEach(_ visitor: (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) {
        taken = true
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.Bound0.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}
