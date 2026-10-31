/// What `size_hint` gives: the fewest items an iterator has left, and the most, where it knows.
public typealias SizeHint = (Swift.UInt, Swift.UInt?)

/// `ControlFlow`: what a `try_fold` goes on with, or what stops it.
public enum Flow<Proceed, Stop> {
    case proceed(Proceed)
    case stop(Stop)
}

/// How the standard library may read an iterator by position, as `TrustedRandomAccess` lets it,
/// which changes which items of it are read: not at all, only where it is not coerced
/// (`TrustedRandomAccessNoCoerce`), or wherever.
public enum Access: Swift.Int, Comparable {
    case sequential
    case positional
    case coercible

    public static func < (left: Access, right: Access) -> Swift.Bool {
        left.rawValue < right.rawValue
    }
}

/// An iterator of the standard library's: each adapter and source is a subclass, which overrides
/// the methods of `Iterator` its Rust type overrides, as it does; every other method is Rust's
/// default. A move of an iterator shares the object, which Rust never reaches again through the
/// place it moved from, so a `&mut` of an iterator is the iterator itself.
public class Iter<Item> {
    /// The drop of an item it gives, where items have a destructor: what drops each item Rust's
    /// methods drop inside the standard library, and those an owning one still holds as it drops.
    var dropItem: ((Item) throws(Panic) -> Void)?

    init() {}

    /// The iterator, its items dropped by `dropItem` wherever the standard library drops one.
    public func dropping(_ dropItem: @escaping (Item) throws(Panic) -> Void) -> Self {
        self.dropItem = dropItem
        return self
    }

    /// Drops `item`, which the standard library gives back to nothing.
    func discard(_ item: Item) throws(Panic) {
        try dropItem?(item)
    }

    /// The drop of the closure an adapter or a source calls, where it owns a value with a
    /// destructor.
    var closureDrop: (() throws(Panic) -> Void)?

    /// The iterator, holding `closure`, which it drops as its Rust type's fields drop it.
    public func holding<each Argument, Output>(_ closure: Owning<repeat each Argument, Output>) -> Self {
        closureDrop = { () throws(Panic) in try closure.drop() }
        return self
    }

    /// Drops the closure it holds.
    func dropClosure() throws(Panic) {
        try closureDrop?()
    }

    /// Drops `source`, then the closure it holds, which drops as a panic of `source`'s unwinds:
    /// an adapter's fields, the iterator it adapts first.
    func dropAdapted<Source>(_ source: Iter<Source>) throws(Panic) {
        try Panics.withCleanup({ () throws(Panic) in try source.drop() }) { () throws(Panic) in try dropClosure() }
    }

    /// `Iterator::next`, which every subclass has.
    public func next() throws(Panic) -> Item? {
        fatalError("an iterator of the runtime without its own `next`")
    }

    /// `DoubleEndedIterator::next_back`, which Rust calls only of an iterator that is one.
    public func nextBack() throws(Panic) -> Item? {
        fatalError("`next_back` of an iterator that is not double-ended")
    }

    public func sizeHint() throws(Panic) -> SizeHint {
        (0, nil)
    }

    /// The drop of the iterator: what it still holds of what it owns. One that owns nothing with
    /// a destructor, or borrows what it gives, drops nothing.
    public func drop() throws(Panic) {}

    /// What `body` gives of `item`, which a panic of `body` drops as it unwinds: an item a
    /// closure of Rust's holds while the program's closure judges it.
    func guarding<Result>(_ item: Item, _ body: () throws(Panic) -> Result) throws(Panic) -> Result {
        do {
            return try body()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try discard(item) }
            throw panic
        }
    }

    /// Whether `predicate` holds of `item`, which it drops where it does not: an item a filter
    /// rejects.
    func kept(_ item: Item, _ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        let holds = try guarding(item) { () throws(Panic) in try predicate(item) }
        if !holds { try discard(item) }
        return holds
    }

    /// Whether `item` was given, which is dropped: an item a statement of Rust's takes and keeps
    /// nothing of.
    func passed(_ item: Item?) throws(Panic) -> Swift.Bool {
        guard let item else { return false }
        try discard(item)
        return true
    }

    /// Drops `item` once `body` gives what it gives, and as a panic of `body` unwinds: a closure's
    /// parameter that its body does not bind.
    func discarding<Result>(_ item: Item, _ body: () throws(Panic) -> Result) throws(Panic) -> Result {
        try Panics.withCleanup(body) { () throws(Panic) in try discard(item) }
    }

    /// `ExactSizeIterator::len`: the hint, which must be exact.
    public func len() throws(Panic) -> Swift.UInt {
        let (lower, upper) = try sizeHint()
        guard upper == lower else {
            let left = upper.map { (known: Swift.UInt) in "Some(\(known))" } ?? "None"
            try Panics.raise("assertion `left == right` failed\n  left: \(left)\n right: Some(\(lower))")
        }
        return lower
    }

    /// Whether it is `TrustedLen`: its hint is exact, or says it holds more than a `usize` counts.
    public var trustedLen: Swift.Bool { false }

    /// How the standard library may read it by position.
    public var access: Access { .sequential }

    /// `MAY_HAVE_SIDE_EFFECT`: whether reading an item by position runs code of the program's.
    public var sideEffects: Swift.Bool { true }

    /// `__iterator_get_unchecked`: the item at `index` from its front, of an iterator read by
    /// position, which leaves it where it is.
    public func item(at index: Swift.UInt) throws(Panic) -> Item {
        fatalError("an item read by position of an iterator that is not read so")
    }

    /// `advance_by`: what is left of `count` once it has taken as many as it has.
    public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var taken: Swift.UInt = 0
        while taken < count {
            guard let item = try next() else { return count - taken }
            try discard(item)
            taken += 1
        }
        return 0
    }

    public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var taken: Swift.UInt = 0
        while taken < count {
            guard let item = try nextBack() else { return count - taken }
            try discard(item)
            taken += 1
        }
        return 0
    }

    public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard try advanceBy(index) == 0 else { return nil }
        return try next()
    }

    public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard try advanceBackBy(index) == 0 else { return nil }
        return try nextBack()
    }

    public func count() throws(Panic) -> Swift.UInt {
        try fold(0) { (counted: Swift.UInt, item: Item) throws(Panic) in
            try discarding(item) { () throws(Panic) in try Integer<Swift.UInt>.add(counted, 1) }
        }
    }

    /// `fold(None, |_, x| Some(x))`: each item it held dropped as it takes the next.
    public func last() throws(Panic) -> Item? {
        try fold(nil) { (previous: Item?, item: Item) throws(Panic) in
            if let previous { try discard(previous) }
            return item
        }
    }

    public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let item = try next() { accumulated = try folder(accumulated, item) }
        return accumulated
    }

    public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let item = try nextBack() { accumulated = try folder(accumulated, item) }
        return accumulated
    }

    public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while let item = try next() {
            switch try folder(accumulated, item) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
    }

    public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while let item = try nextBack() {
            switch try folder(accumulated, item) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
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

/// `usize::saturating_sub`.
func saturatingSub(_ left: Swift.UInt, _ right: Swift.UInt) -> Swift.UInt {
    left > right ? left - right : 0
}

/// What a fold that cannot stop ends with.
func folded<Accumulated>(_ flow: Flow<Accumulated, Never>) -> Accumulated {
    switch flow {
    case .proceed(let accumulated): return accumulated
    }
}

/// An iterator behind a `&mut`, as Rust's `impl Iterator for &mut I` steps the one it borrows:
/// what it forwards it forwards, and what it does not is Rust's default over those.
public final class ByRef<Item>: Iter<Item> {
    let source: Iter<Item>

    public init(_ source: Iter<Item>) {
        self.source = source
    }

    override public func next() throws(Panic) -> Item? { try source.next() }
    override public func nextBack() throws(Panic) -> Item? { try source.nextBack() }
    override public func sizeHint() throws(Panic) -> SizeHint { try source.sizeHint() }
    override public func len() throws(Panic) -> Swift.UInt { try source.len() }
    override public var trustedLen: Swift.Bool { source.trustedLen }
    override public func advanceBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override public func advanceBackBy(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count)
    }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }

    /// A fold of what it borrows is a `try_fold` of it, which leaves it where the fold ends.
    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try source.tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }
}

/// `Iterator` of `Value`: an impl of the program's, whose methods take the iterator through a
/// `&mut`, as Rust's do. A method the impl writes is its own, and any other Rust's default.
public protocol IteratorWitness {
    associatedtype Value
    associatedtype Item
    static func next(_ iterator: MutRef<Value>) throws(Panic) -> Item?
    static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint
    static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item?
    static func count(_ iterator: Value) throws(Panic) -> Swift.UInt
    static func last(_ iterator: Value) throws(Panic) -> Item?
}

extension IteratorWitness {
    public static func sizeHint(_ iterator: Value) throws(Panic) -> SizeHint {
        (0, nil)
    }

    public static func nth(_ iterator: MutRef<Value>, _ index: Swift.UInt) throws(Panic) -> Item? {
        var skipped: Swift.UInt = 0
        while skipped < index {
            guard try next(iterator) != nil else { return nil }
            skipped += 1
        }
        return try next(iterator)
    }

    public static func count(_ iterator: Value) throws(Panic) -> Swift.UInt {
        var held = iterator
        let place = MutRef(get: { held }, set: { written in held = written })
        var counted: Swift.UInt = 0
        while try next(place) != nil { counted = try Integer<Swift.UInt>.add(counted, 1) }
        return counted
    }

    public static func last(_ iterator: Value) throws(Panic) -> Item? {
        var held = iterator
        let place = MutRef(get: { held }, set: { written in held = written })
        var last: Item? = nil
        while let item = try next(place) { last = item }
        return last
    }
}

/// An iterator of the program's, stepped by its impl, as the standard library's adapters hold
/// one.
public final class Stepped<Witness: IteratorWitness>: Iter<Witness.Item> {
    var iterator: Witness.Value

    public init(_ iterator: Witness.Value) {
        self.iterator = iterator
    }

    var place: MutRef<Witness.Value> {
        MutRef(get: { self.iterator }, set: { written in self.iterator = written })
    }

    override public func next() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.sizeHint(iterator) }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }
    override public func count() throws(Panic) -> Swift.UInt { try Witness.count(iterator) }
    override public func last() throws(Panic) -> Witness.Item? { try Witness.last(iterator) }
}

/// An iterator of the program's behind a `&mut`, stepped in the place it borrows, as Rust's
/// `impl Iterator for &mut I` forwards to it.
public final class Borrowed<Witness: IteratorWitness>: Iter<Witness.Item> {
    let place: MutRef<Witness.Value>

    public init(_ place: MutRef<Witness.Value>) {
        self.place = place
    }

    override public func next() throws(Panic) -> Witness.Item? { try Witness.next(place) }
    override public func sizeHint() throws(Panic) -> SizeHint { try Witness.sizeHint(place.value) }
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Witness.Item? { try Witness.nth(place, index) }
}

/// What a standard iterator is to a bound by `Iterator`: the iterator, stepped by its own methods.
public enum Iterating<Item>: IteratorWitness {
    public typealias Value = Iter<Item>

    public static func next(_ iterator: MutRef<Iter<Item>>) throws(Panic) -> Item? {
        try iterator.value.next()
    }

    public static func sizeHint(_ iterator: Iter<Item>) throws(Panic) -> SizeHint {
        try iterator.sizeHint()
    }

    public static func nth(_ iterator: MutRef<Iter<Item>>, _ index: Swift.UInt) throws(Panic) -> Item? {
        try iterator.value.nth(index)
    }

    public static func count(_ iterator: Iter<Item>) throws(Panic) -> Swift.UInt {
        try iterator.count()
    }

    public static func last(_ iterator: Iter<Item>) throws(Panic) -> Item? {
        try iterator.last()
    }
}
