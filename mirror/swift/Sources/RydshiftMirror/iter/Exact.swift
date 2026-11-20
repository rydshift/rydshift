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

/// What a `&mut` of a standard iterator of the class `Source` is to a bound by
/// `ExactSizeIterator`, Rust's `impl ExactSizeIterator for &mut I`: the length of the iterator it
/// borrows.
public enum ExactIteratingThrough<Item, Source: Iter<Item>>: ExactSizeIteratorWitness {
    public typealias Value = Source
    public typealias Bound0 = IteratingThrough<Item, Source>

    public static func len(_ iterator: Source) throws(Panic) -> Swift.UInt {
        try iterator.len()
    }
}

