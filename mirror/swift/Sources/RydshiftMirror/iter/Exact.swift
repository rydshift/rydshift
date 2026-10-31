// `ExactSizeIterator` as a witness, the standard library's impls of it, and an iterator a bound
// says the length of that an adapter of the standard library holds.

/// `ExactSizeIterator` of `Value`, beside `Bound0`, its impl of `Iterator`. `len` is the impl's
/// where it writes one, and Rust's default otherwise.
public protocol ExactSizeIteratorWitness {
    associatedtype Value
    associatedtype Bound0: IteratorWitness where Bound0.Value == Value
    static func len(_ iterator: Value) throws(Panic) -> Swift.UInt
}

extension ExactSizeIteratorWitness {
    /// Rust's default: the hint of the impl of `Iterator`, which must be exact.
    public static func len(_ iterator: Value) throws(Panic) -> Swift.UInt {
        try Stepped<Bound0>(iterator).len()
    }
}

/// What a standard iterator of the class `Source` is to a bound by `ExactSizeIterator`.
public enum ExactIteratingAs<Item, Source: Iter<Item>>: ExactSizeIteratorWitness {
    public typealias Value = Source
    public typealias Bound0 = IteratingAs<Item, Source>

    public static func len(_ iterator: Source) throws(Panic) -> Swift.UInt {
        try iterator.len()
    }
}

/// An iterator a bound says the length of that an adapter of the standard library holds: stepped
/// by its impl of `Iterator` and asked its length by its impl of `ExactSizeIterator`. One the
/// adapter owns is dropped by `dropIterator` as the adapter drops, after what `count` and `last`
/// left of it, which step it in place; one with nothing to drop is counted by its impl.
public final class SteppedExact<Witness: ExactSizeIteratorWitness>: Iter<Witness.Bound0.Item> {
    var iterator: Witness.Value
    let dropIterator: ((Witness.Value) throws(Panic) -> Void)?

    public init(_ iterator: Witness.Value) {
        self.iterator = iterator
        self.dropIterator = nil
    }

    public init(_ iterator: Witness.Value, _ dropIterator: @escaping (Witness.Value) throws(Panic) -> Void) {
        self.iterator = iterator
        self.dropIterator = dropIterator
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { (written: Witness.Value) in self.iterator = written })
    }

    override public func drop() throws(Panic) { try dropIterator?(iterator) }
    override public func next() throws(Panic) -> Witness.Bound0.Item? { try Witness.Bound0.next(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator) }
    override public func len() throws(Panic) -> Swift.UInt { try Witness.len(iterator) }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.Bound0.nth(place, index)
    }

    override public func count() throws(Panic) -> Swift.UInt {
        guard dropIterator == nil else { return try super.count() }
        return try Witness.Bound0.count(iterator)
    }

    override public func last() throws(Panic) -> Witness.Bound0.Item? {
        guard dropIterator == nil else { return try super.last() }
        return try Witness.Bound0.last(iterator)
    }
}
