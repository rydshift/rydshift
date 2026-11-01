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
}

/// What `into_iter` makes of a collection of the standard library's is one of the runtime's
/// iterators, which drops what it still holds.
extension IntoIteratorWitness where IntoIter == Iter<Item> {
    public static func _dropIntoIter(_ iterator: Iter<Item>) throws(Panic) { try iterator.drop() }
}

/// `DoubleEndedIterator` of `Value`, beside `Bound0`, its impl of `Iterator`. A method the impl
/// writes is its own, and any other Rust's default.
public protocol DoubleEndedIteratorWitness {
    associatedtype Value
    associatedtype Bound0: IteratorWitness where Bound0.Value == Value
    static func nextBack(_ iterator: MutRef<Value>) throws(Panic) -> Bound0.Item?
    static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item?
}

extension DoubleEndedIteratorWitness {
    /// `advance_back_by`, then `next_back`.
    public static func nthBack(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Bound0.Item? {
        var skipped: Swift.UInt = 0
        while skipped < index {
            guard try nextBack(iterator) != nil else { return nil }
            skipped += 1
        }
        return try nextBack(iterator)
    }
}

/// What a standard iterator of the class `Source` is to a bound by `Iterator`: the iterator,
/// stepped by its own methods, as the class it is.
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
        try iterator.count()
    }

    public static func last(_ iterator: Source) throws(Panic) -> Item? {
        try iterator.last()
    }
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
}

extension Vec {
    /// `IntoIterator` of a vector: its elements given up, which the standard library reads one
    /// after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Iter<T> {
            Elements(value.elements, .sequential)
        }
    }

    /// `IntoIterator` of a vector of `Copy` elements, which the standard library may read by
    /// position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Iter<T> {
            Elements(value.elements, .positional)
        }
    }

    /// `IntoIterator` of a vector whose elements have glue: what remains is dropped when its
    /// `IntoIter` is dropped by generic code.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Iter<T> {
            Elements(value.elements, .sequential).dropping { (element: T) throws(Panic) in
                try Glue.drop(element)
            }
        }
    }
}

extension Arrays {
    /// `IntoIterator` of an array: its elements given up, read one after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: [T]) throws(Panic) -> Iter<T> {
            Elements(value, .sequential)
        }
    }

    /// `IntoIterator` of an array of `Copy` elements, read by position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: [T]) throws(Panic) -> Iter<T> {
            Elements(value, .positional)
        }
    }
}

extension Option {
    /// `IntoIterator` of an option: its payload, where it has one.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = T?
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: T?) throws(Panic) -> Iter<T> {
            Elements(optional: value)
        }
    }
}

/// An iterator of the program's, or one a bound hands in, that an adapter of the standard library
/// owns: stepped by its impl, and dropped by `dropIterator` as the adapter drops. `count` and
/// `last` are the defaults, which step it in place, so the drop sees what they left.
public final class SteppedOwning<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value
    let dropIterator: (Witness.Value) throws(Panic) -> Void

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override public func drop() throws(Panic) { try dropIterator(iterator) }
    override public func next() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }
}

/// A double-ended iterator a bound hands in that an adapter of the standard library owns: stepped
/// from either end by its impls, and dropped by `dropIterator` as the adapter drops.
public final class SteppedBack<Witness: DoubleEndedIteratorWitness>: Iter<Witness.Bound0.Item> {
    var iterator: Witness.Value
    let dropIterator: (Witness.Value) throws(Panic) -> Void

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override public func drop() throws(Panic) { try dropIterator(iterator) }
    override public func next() throws(Panic) -> Witness.Bound0.Item? { try Witness.Bound0.next(place) }
    override public func nextBack() throws(Panic) -> Witness.Bound0.Item? { try Witness.nextBack(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator) }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.Bound0.nth(place, index)
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.nthBack(place, index)
    }
}
