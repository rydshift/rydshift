// `ExactSizeIterator` as a witness, the standard library's impls of it, and an iterator a bound
// says the length of that an adapter of the standard library holds.

/// `ExactSizeIterator` of `Value`, beside `Bound0`, its impl of `Iterator`. `len` is the impl's
/// where it writes one, and Rust's default otherwise.
public protocol ExactSizeIteratorWitness: ExactSizeProvidedWitness {
    associatedtype Value
    associatedtype Bound0: IteratorWitness where Bound0.Value == Value
    static func len(_ iterator: Value) throws(Panic) -> Swift.UInt
    /// `len` where the standard library calls it, which an impl's own that tracks its caller
    /// reports.
    static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt
}

extension ExactSizeIteratorWitness {
    /// An impl whose own `len` tracks no caller is handed no location.
    public static func len(_ iterator: Value, at location: Location) throws(Panic) -> Swift.UInt {
        try len(iterator)
    }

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
/// adapter owns is dropped by `dropIterator` as the adapter drops, unless `count` or `last` of its
/// impl took it, which drop it themselves.
public final class SteppedExact<Witness: ExactSizeIteratorWitness>: Iter<Witness.Bound0.Item> {
    var iterator: Witness.Value
    let dropIterator: ((Witness.Value) throws(Panic) -> Void)?
    /// Whether `count` or `last` took the iterator.
    var taken = false

    override var programIterator: Any? { iterator }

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

    override func dropImpl() throws(Panic) {
        guard !taken else { return }
        try dropIterator?(iterator)
    }

    override func nextImpl() throws(Panic) -> Witness.Bound0.Item? { try Witness.Bound0.next(place) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator) }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try Witness.Bound0.sizeHint(iterator, at: location) }
    override func lenImpl() throws(Panic) -> Swift.UInt { try Witness.len(iterator) }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try Witness.len(iterator, at: location) }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Witness.Bound0.Item? {
        try Witness.Bound0.nth(place, index)
    }

    override func countImpl() throws(Panic) -> Swift.UInt {
        taken = true
        return try Witness.Bound0.count(iterator)
    }

    override func lastImpl() throws(Panic) -> Witness.Bound0.Item? {
        taken = true
        return try Witness.Bound0.last(iterator)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.Bound0.fold(iterator, initial, Owning(escaped, drop: nil))
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.Bound0.tryFold(place, initial, folder)
    }

    override func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        taken = true
        return try withoutActuallyEscaping(folder) {
            (escaped: @escaping (Accumulated, Witness.Bound0.Item) throws(Panic) -> Accumulated) throws(Panic) -> Accumulated in
            try Witness.Bound0.fold(iterator, initial, Owning(escaped, drop: nil), at: location)
        }
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Witness.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try Witness.Bound0.tryFold(place, initial, folder, at: location)
    }

    override func forEachImpl(_ visitor: (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) {
        taken = true
        try withoutActuallyEscaping(visitor) {
            (escaped: @escaping (Witness.Bound0.Item) throws(Panic) -> Void) throws(Panic) -> Void in
            try Witness.Bound0.forEach(iterator, Owning(escaped, drop: nil))
        }
    }
}
