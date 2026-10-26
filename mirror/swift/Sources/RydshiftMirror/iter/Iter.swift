/// What `size_hint` gives: the fewest items an iterator has left, and the most, where it knows.
public typealias SizeHint = (Swift.UInt, Swift.UInt?)

/// An iterator of the standard library's: each adapter and source is a subclass whose `next` is
/// Rust's. A move of an iterator shares the object, which Rust never reaches again through the
/// place it moved from, so a `&mut` of an iterator is the iterator itself.
public class Iter<Item> {
    init() {}

    /// `Iterator::next`, which every subclass has.
    public func next() throws(Panic) -> Item? {
        fatalError("an iterator of the runtime without its own `next`")
    }

    /// `DoubleEndedIterator::next_back`, which Rust calls only of an iterator that is one.
    public func nextBack() throws(Panic) -> Item? {
        fatalError("`next_back` of an iterator that is not double-ended")
    }

    /// `Iterator::size_hint`, by default Rust's: nothing known.
    public func sizeHint() throws(Panic) -> SizeHint {
        (0, nil)
    }

    /// `ExactSizeIterator::len`, by default Rust's: the hint, which must be exact.
    public func len() throws(Panic) -> Swift.UInt {
        let (lower, upper) = try sizeHint()
        guard upper == lower else {
            let left = upper.map { (known: Swift.UInt) in "Some(\(known))" } ?? "None"
            try Panics.raise("assertion `left == right` failed\n  left: \(left)\n right: Some(\(lower))")
        }
        return lower
    }

    /// `Iterator::nth`: the item `index` places on, each one before it taken and dropped.
    public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        var skipped: Swift.UInt = 0
        while skipped < index {
            guard try next() != nil else { return nil }
            skipped += 1
        }
        return try next()
    }

    /// `DoubleEndedIterator::nth_back`.
    public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        var skipped: Swift.UInt = 0
        while skipped < index {
            guard try nextBack() != nil else { return nil }
            skipped += 1
        }
        return try nextBack()
    }
}

/// `usize::saturating_add`.
func saturatingAdd(_ left: Swift.UInt, _ right: Swift.UInt) -> Swift.UInt {
    let (sum, overflow) = left.addingReportingOverflow(right)
    return overflow ? Swift.UInt.max : sum
}

/// `usize::checked_add`.
func checkedAdd(_ left: Swift.UInt, _ right: Swift.UInt) -> Swift.UInt? {
    let (sum, overflow) = left.addingReportingOverflow(right)
    return overflow ? nil : sum
}

/// `Iterator` of `Value`: an impl of the program's, whose methods take the iterator through a
/// `&mut`, as Rust's do.
public protocol IteratorWitness {
    associatedtype Value
    associatedtype Item
    static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item?
    static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint
}

extension IteratorWitness {
    /// Rust's default `size_hint`, where an impl writes none.
    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        (0, nil)
    }
}

/// An iterator of the program's, stepped by its impl, as the standard library's adapters hold
/// one.
public final class Stepped<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value

    public init(_ iterator: Witness.Value) {
        self.iterator = iterator
    }

    override public func next() throws(Panic) -> Witness.Item? {
        try Witness.next(MutRef(get: { self.iterator }, set: { written in self.iterator = written }))
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        try Witness.sizeHint(iterator)
    }
}

/// An iterator of the program's behind a `&mut`, stepped in the place it borrows.
public final class Borrowed<Witness: IteratorWitness>: Iter<Witness.Item> {
    let place: MutRef<Witness.Value>

    public init(_ place: MutRef<Witness.Value>) {
        self.place = place
    }

    override public func next() throws(Panic) -> Witness.Item? {
        try Witness.next(place)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        try Witness.sizeHint(place.value)
    }
}

/// What a standard iterator is to a bound by `Iterator`: the iterator, stepped by its own `next`.
public enum Iterating<Item>: IteratorWitness {
    public typealias Value = Iter<Item>

    public static func next(_ iterator: MutRef<Iter<Item>>) throws(Panic) -> Item? {
        try iterator.value.next()
    }

    public static func sizeHint(_ iterator: Iter<Item>) throws(Panic) -> SizeHint {
        try iterator.sizeHint()
    }
}
