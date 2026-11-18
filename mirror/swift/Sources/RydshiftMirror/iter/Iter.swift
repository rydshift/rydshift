/// What `size_hint` gives: the fewest items an iterator has left, and the most, where it knows.
public typealias SizeHint = (Swift.UInt, Swift.UInt?)

/// `ControlFlow`: what a `try_fold` goes on with, or what stops it.
public enum Flow<Proceed, Stop> {
    case proceed(Proceed)
    case stop(Stop)
}

extension Flow {
    /// What it goes on with, where it goes on.
    public var proceeded: Proceed? {
        guard case .proceed(let value) = self else { return nil }
        return value
    }

    /// `Try::branch` of it: the `ControlFlow` of what it goes on with or what stops it, held as a
    /// `Result` is, `Continue` first.
    public var branched: RustResult<Proceed, Stop> {
        switch self {
        case .proceed(let value): return .ok(value)
        case .stop(let stop): return .err(stop)
        }
    }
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
    /// Another iterator moved into this object's stable place.
    var exchange: Iter<Item>?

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
    func discardImpl(_ item: Item) throws(Panic) {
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
    func nextImpl() throws(Panic) -> Item? {
        fatalError("an iterator of the runtime without its own `next`")
    }

    /// `DoubleEndedIterator::next_back`, which Rust calls only of an iterator that is one.
    func nextBackImpl() throws(Panic) -> Item? {
        fatalError("`next_back` of an iterator that is not double-ended")
    }

    /// A tracked caller's `next_back`; subclasses whose implementation can panic override it.
    func nextBackImpl(at location: Location) throws(Panic) -> Item? {
        try nextBack()
    }

    func sizeHintImpl() throws(Panic) -> SizeHint {
        (0, nil)
    }

    /// `size_hint` where the standard library calls it.
    func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint {
        try sizeHintImpl()
    }

    /// The drop of the iterator: what it still holds of what it owns. One that owns nothing with
    /// a destructor, or borrows what it gives, drops nothing.
    func dropImpl() throws(Panic) {}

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

    /// `len` where the standard library calls it.
    func lenImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try lenImpl()
    }

    /// `ExactSizeIterator::len`: the hint, which must be exact.
    func lenImpl() throws(Panic) -> Swift.UInt {
        let (lower, upper) = try sizeHint(at: StdLocations.current.iterators.iteratorLenSizeHint)
        guard upper == lower else {
            let left = upper.map { (known: Swift.UInt) in "Some(\(known))" } ?? "None"
            try Panics.raise(
                "assertion `left == right` failed\n  left: \(left)\n right: Some(\(lower))",
                at: StdLocations.current.iterators.exactSizeIteratorLen)
        }
        return lower
    }

    /// Whether it is `TrustedLen`: its hint is exact, or says it holds more than a `usize` counts.
    var trustedLenImpl: Swift.Bool { false }

    /// The program's iterator it steps by its impls, where it holds one, which that iterator's
    /// own `Debug` formats.
    var programIterator: Any? { nil }

    /// What it still holds, front to back, where it is a list of items: what the `Debug` of a
    /// collection's iterator writes.
    var heldItems: [Item]? { nil }

    /// The buffer of the vector whose `IntoIter` it is or adapts, through adapters that are
    /// `InPlaceIterable`, which a `collect` of it into a vector may reuse as Rust's does.
    var inPlaceImpl: VecBuffer? { nil }

    /// How the standard library may read it by position.
    var accessImpl: Access { .sequential }

    /// `MAY_HAVE_SIDE_EFFECT`: whether reading an item by position runs code of the program's.
    var sideEffectsImpl: Swift.Bool { true }

    /// `__iterator_get_unchecked`: the item at `index` from its front, of an iterator read by
    /// position, which leaves it where it is.
    func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        fatalError("an item read by position of an iterator that is not read so")
    }

    /// `advance_by`: what is left of `count` once it has taken as many as it has.
    func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var taken: Swift.UInt = 0
        while taken < count {
            guard let item = try next() else { return count - taken }
            try discard(item)
            taken += 1
        }
        return 0
    }

    func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        var taken: Swift.UInt = 0
        while taken < count {
            guard let item = try nextBack() else { return count - taken }
            try discard(item)
            taken += 1
        }
        return 0
    }

    /// A tracked caller's `advance_back_by`.
    func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try advanceBackBy(count)
    }

    func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard try advanceBy(index) == 0 else { return nil }
        return try next()
    }

    func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard try advanceBackBy(index) == 0 else { return nil }
        return try nextBack()
    }

    func countImpl() throws(Panic) -> Swift.UInt {
        try fold(0) { (counted: Swift.UInt, item: Item) throws(Panic) in
            try discarding(item) { () throws(Panic) in try Integer<Swift.UInt>.add(
                counted, 1, at: StdLocations.current.iterators.iteratorCountAdd) }
        }
    }


    /// A tracked caller's `count`.
    func countImpl(at location: Location) throws(Panic) -> Swift.UInt {
        try count()
    }

    /// `fold(None, |_, x| Some(x))`: each item it held dropped as it takes the next.
    func lastImpl() throws(Panic) -> Item? {
        try fold(nil) { (previous: Item?, item: Item) throws(Panic) in
            if let previous { try discard(previous) }
            return item
        }
    }


    /// A tracked caller's `last`.
    func lastImpl(at location: Location) throws(Panic) -> Item? {
        try last()
    }

    /// `copied`: a copy of a value Swift holds is the value, in its distinct adapter type.
    func copiedImpl() -> CopiedIter<Item> {
        CopiedIter(self)
    }

    func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let item = try next() { accumulated = try folder(accumulated, item) }
        return accumulated
    }

    func forEachImpl(_ visitor: (Item) throws(Panic) -> Void) throws(Panic) {
        try fold(()) { (_: Void, item: Item) throws(Panic) in try visitor(item) }
    }

    func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        while let item = try nextBack() { accumulated = try folder(accumulated, item) }
        return accumulated
    }

    func tryFoldImpl<Accumulated, Stop>(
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

    func tryRfoldImpl<Accumulated, Stop>(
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

    // Each fold where the standard library calls it, which only an impl's own that tracks its
    // caller reports: an iterator of the program's hands it to its witness.
    func foldImpl<Accumulated>(
        _ initial: Accumulated, at location: Location, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try foldImpl(initial, folder)
    }

    func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryFoldImpl(initial, folder)
    }

    func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, at location: Location,
        _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryRfoldImpl(initial, folder)
    }

    // An impl's own of each provided consumer, which a holder of an iterator of the program's
    // answers from its witness (`OwnConsumers.swift`); no other iterator has one.
    func ownTryForEachImpl<Stop>(_ visitor: (Item) throws(Panic) -> Flow<Void, Stop>) throws(Panic) -> Flow<Void, Stop>? {
        nil
    }
    func ownTryFindImpl<Stop>(_ predicate: (Item) throws(Panic) -> Flow<Swift.Bool, Stop>) throws(Panic)
        -> Flow<Item?, Stop>?
    {
        nil
    }
    func ownTryReduceImpl<Stop>(_ reducer: (Item, Item) throws(Panic) -> Flow<Item, Stop>) throws(Panic)
        -> Flow<Item?, Stop>?
    {
        nil
    }
    func ownAnyImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? { nil }
    func ownAllImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool? { nil }
    func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item?? { nil }
    func ownPositionImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt?? { nil }
    func ownFindMapImpl<Mapped>(_ mapper: (Item) throws(Panic) -> Mapped?) throws(Panic) -> Mapped?? { nil }
    func ownReduceImpl(_ reducer: (Item, Item) throws(Panic) -> Item) throws(Panic) -> Item?? { nil }
    // These where the standard library calls them, which only an impl's own that tracks its caller
    // reports: an iterator of the program's hands it to its witness.
    func ownAnyImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try ownAnyImpl(predicate)
    }
    func ownFindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        try ownFindImpl(predicate)
    }
    /// The impl's own `rfind`, which only a double-ended iterator of the program's has.
    func ownRfindImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Item?? {
        nil
    }
    func ownAllImpl(_ predicate: (Item) throws(Panic) -> Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool? {
        try ownAllImpl(predicate)
    }
    func ownReduceImpl(_ reducer: (Item, Item) throws(Panic) -> Item, at location: Location) throws(Panic) -> Item?? {
        try ownReduceImpl(reducer)
    }
    func ownMaxByImpl(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? { nil }
    func ownMinByImpl(_ compare: (Item, Item) throws(Panic) -> Ordering) throws(Panic) -> Item?? { nil }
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

    /// What its defaults pass over is dropped as the iterator it borrows drops its items.
    override func discardImpl(_ item: Item) throws(Panic) {
        try source.discard(item)
    }

    override func nextImpl() throws(Panic) -> Item? { try source.next() }
    override func nextBackImpl() throws(Panic) -> Item? { try source.nextBack() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }

    /// A fold of what it borrows is a `try_fold` of it, which leaves it where the fold ends.
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try source.tryFold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        folded(try source.tryRfold(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryFold(initial, folder)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try source.tryRfold(initial, folder)
    }
}

/// A `Box` of an iterator, as Rust's `impl Iterator for Box<I>`: what it forwards to the
/// iterator it holds, `next`, `size_hint`, `nth`, `last`, `next_back`, `nth_back` and `len`, and
/// Rust's defaults over its own `next` for the rest. It drops what it holds as the box does.
public final class Boxed<Item>: Iter<Item> {
    let source: Iter<Item>

    public init(_ source: Iter<Item>) {
        self.source = source
    }

    override func discardImpl(_ item: Item) throws(Panic) {
        try source.discard(item)
    }

    override func nextImpl() throws(Panic) -> Item? { try source.next() }
    override func nextBackImpl() throws(Panic) -> Item? { try source.nextBack() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }
    override func lastImpl() throws(Panic) -> Item? { try source.last() }
    override func dropImpl() throws(Panic) { try source.drop() }
}
