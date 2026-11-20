// The iterators that forward to one they hold, as Rust's impls for `&mut I` and `Box<I>` do: each
// hands on what Rust's impl hands on, from where Rust's calls it, and Rust's defaults over its own
// `next` stand for the rest. Of a trait object, which is unsized, Rust's folds never reach the
// value's own.

/// An iterator behind a `&mut`, as Rust's `impl Iterator for &mut I` steps the one it borrows:
/// what it forwards it forwards, and what it does not is Rust's default over those.
public final class ByRef<Item>: Iter<Item> {
    let source: Iter<Item>
    /// Whether what it borrows is sized, whose `try_fold` and `try_rfold` its folds run through.
    let sized: Swift.Bool

    public init(_ source: Iter<Item>) {
        self.source = source
        sized = true
    }

    /// A `&mut` of a trait object, whose folds are Rust's defaults over its `next`.
    public init(object source: Iter<Item>) {
        self.source = source
        sized = false
    }

    /// What its defaults pass over is dropped as the iterator it borrows drops its items.
    override func discardImpl(_ item: Item) throws(Panic) {
        try source.discard(item)
    }

    override func nextImpl() throws(Panic) -> Item? {
        try source.next(at: StdLocations.current.iterators.mutRefNextNext)
    }
    override func nextBackImpl() throws(Panic) -> Item? {
        try source.nextBack(at: StdLocations.current.iterators.mutRefNextBackNextBack)
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        try source.sizeHint(at: StdLocations.current.iterators.mutRefSizeHintSizeHint)
    }
    override func lenImpl() throws(Panic) -> Swift.UInt {
        try source.len(at: StdLocations.current.iterators.mutRefLenLen)
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try source.isEmpty(at: StdLocations.current.iterators.mutRefIsEmptyIsEmpty)
    }
    override var trustedLenImpl: Swift.Bool { source.trustedLen }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count, at: StdLocations.current.iterators.mutRefAdvanceByAdvanceBy)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: StdLocations.current.iterators.mutRefAdvanceBackByAdvanceBackBy)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nth(index, at: StdLocations.current.iterators.mutRefNthNth)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nthBack(index, at: StdLocations.current.iterators.mutRefNthBackNthBack)
    }

    /// A fold of what it borrows is a `try_fold` of it, which leaves it where the fold ends.
    override func foldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard sized else { return try super.foldImpl(initial, folder) }
        return folded(try tryFoldImpl(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        guard sized else { return try super.rfoldImpl(initial, folder) }
        return folded(try tryRfoldImpl(initial) { (accumulated: Accumulated, item: Item) throws(Panic) -> Flow<Accumulated, Never> in
            .proceed(try folder(accumulated, item))
        })
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard sized else { return try super.tryFoldImpl(initial, folder) }
        return try source.tryFold(initial, at: StdLocations.current.iterators.mutRefTryFoldTryFold, folder)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        guard sized else { return try super.tryRfoldImpl(initial, folder) }
        return try source.tryRfold(initial, at: StdLocations.current.iterators.mutRefTryRfoldTryRfold, folder)
    }
}

/// A `Box` of an iterator, as Rust's `impl Iterator for Box<I>`: what it forwards to the
/// iterator it holds, `next`, `size_hint`, `nth`, `next_back`, `nth_back`, `len`, `is_empty` and,
/// of a sized one, `last`, and Rust's defaults over its own `next` for the rest. It drops what it
/// holds as the box does.
public final class Boxed<Item>: Iter<Item> {
    let source: Iter<Item>
    /// Whether what it holds is sized, whose own `last` its `last` is.
    let sized: Swift.Bool

    public init(_ source: Iter<Item>) {
        self.source = source
        sized = true
    }

    /// A box of a trait object, whose `last` is Rust's default over its `next`.
    public init(object source: Iter<Item>) {
        self.source = source
        sized = false
    }

    override func discardImpl(_ item: Item) throws(Panic) {
        try source.discard(item)
    }

    override func nextImpl() throws(Panic) -> Item? {
        try source.next(at: StdLocations.current.iterators.boxNextNext)
    }
    override func nextBackImpl() throws(Panic) -> Item? {
        try source.nextBack(at: StdLocations.current.iterators.boxNextBackNextBack)
    }
    override func sizeHintImpl() throws(Panic) -> SizeHint {
        try source.sizeHint(at: StdLocations.current.iterators.boxSizeHintSizeHint)
    }
    override func lenImpl() throws(Panic) -> Swift.UInt {
        try source.len(at: StdLocations.current.iterators.boxLenLen)
    }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool {
        try source.isEmpty(at: StdLocations.current.iterators.boxIsEmptyIsEmpty)
    }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nth(index, at: StdLocations.current.iterators.boxNthNth)
    }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? {
        try source.nthBack(index, at: StdLocations.current.iterators.boxNthBackNthBack)
    }
    override func lastImpl() throws(Panic) -> Item? {
        guard sized else { return try super.lastImpl() }
        return try source.last(at: StdLocations.current.iterators.boxLastSource)
    }
    override func dropImpl() throws(Panic) { try source.drop() }
}

/// A trait object's iterator: of the value it holds, only what Rust reaches through a vtable, the
/// methods that do not need `Self: Sized`, and Rust's defaults over those for the rest, so an
/// override of `count` or `fold` of the value's is never reached.
public final class ObjectSafe<Item>: Iter<Item> {
    let source: Iter<Item>

    public init(_ source: Iter<Item>) {
        self.source = source
    }

    override func discardImpl(_ item: Item) throws(Panic) { try source.discard(item) }
    override func dropImpl() throws(Panic) { try source.drop() }
    override func nextImpl() throws(Panic) -> Item? { try source.next() }
    override func nextImpl(at location: Location) throws(Panic) -> Item? { try source.next(at: location) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { try source.sizeHint() }
    override func sizeHintImpl(at location: Location) throws(Panic) -> SizeHint { try source.sizeHint(at: location) }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nth(index) }
    override func nthImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        try source.nth(index, at: location)
    }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBy(count) }
    override func advanceByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try source.advanceBy(count, at: location)
    }
    override func nextBackImpl() throws(Panic) -> Item? { try source.nextBack() }
    override func nextBackImpl(at location: Location) throws(Panic) -> Item? { try source.nextBack(at: location) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try source.nthBack(index) }
    override func nthBackImpl(_ index: Swift.UInt, at location: Location) throws(Panic) -> Item? {
        try source.nthBack(index, at: location)
    }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try source.advanceBackBy(count) }
    override func advanceBackByImpl(_ count: Swift.UInt, at location: Location) throws(Panic) -> Swift.UInt {
        try source.advanceBackBy(count, at: location)
    }
    override func lenImpl() throws(Panic) -> Swift.UInt { try source.len() }
    override func lenImpl(at location: Location) throws(Panic) -> Swift.UInt { try source.len(at: location) }
    override func isEmptyImpl() throws(Panic) -> Swift.Bool { try source.isEmpty() }
    override func isEmptyImpl(at location: Location) throws(Panic) -> Swift.Bool { try source.isEmpty(at: location) }
}
