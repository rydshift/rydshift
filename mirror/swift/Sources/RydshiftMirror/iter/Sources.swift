/// The elements of an array, a vector, a slice or an option, from both ends: what `iter` lends of
/// a slice and `into_iter` gives up of the others. How the standard library may read it by
/// position is its Rust type's: a slice's iterator wherever, a vector's or an array's where its
/// elements are `Copy`, an option's not at all.
public final class Elements<Item>: Iter<Item> {
    var elements: ArraySlice<Item>
    var reading: Access
    var front: Swift.Int
    var back: Swift.Int
    /// The buffer of the vector it gives up the elements of, where it is a `vec::IntoIter`, and
    /// whether it is that iterator itself rather than `Copied` or `Cloned` of it.
    var buffer: VecBuffer?
    var direct = true
    /// The buffer of the deque it gives up the elements of, where it is a deque's `IntoIter`,
    /// which a deque collected from it keeps; no vector collects in it.
    var dequeBuffer: VecBuffer?
    /// Where the deque it was made of began in its buffer, which a deque collected from it keeps.
    var dequeHead: Swift.UInt = 0
    /// Where a deque's `Iter` or `IterMut` gives way from its first slice's iterator to its
    /// second's, which `next` swaps to the back once the first runs out and `next_back` to the
    /// front once the second does, as Rust's swaps them; a fold steps through both unswapped.
    var dequeSplit: Swift.Int?

    public init(_ elements: ArraySlice<Item>, _ reading: Access) {
        self.elements = elements
        self.reading = reading
        front = elements.startIndex
        back = elements.endIndex
    }

    public convenience init(_ elements: [Item], _ reading: Access) {
        self.init(elements[...], reading)
    }

    /// What an `Option` gives up: its payload, where it has one.
    public convenience init(optional: Item?) {
        self.init(optional.map { (payload: Item) in [payload] } ?? [], .sequential)
    }

    /// Drops the elements of `range`, which it no longer holds, as a slice's are dropped.
    func dropped(_ range: Range<Swift.Int>) throws(Panic) {
        guard let dropItem, !range.isEmpty else { return }
        try Panics.dropAll(Array(elements[range]), dropItem)
    }

    /// The drop: the elements it has not given up, as `vec::IntoIter`'s drops them.
    override func dropImpl() throws(Panic) {
        let left = front..<back
        front = back
        try dropped(left)
    }

    var left: Swift.UInt { Swift.UInt(back - front) }

    override var heldItems: [Item]? { Swift.Array(elements[front..<back]) }

    /// The deque's split, within what is left: a fold may have stepped past it from either end.
    var dequeBoundary: Swift.Int? {
        dequeSplit.map { (split: Swift.Int) in Swift.min(Swift.max(split, front), back) }
    }

    override func nextImpl() throws(Panic) -> Item? {
        if dequeBoundary == front { dequeSplit = back }
        guard front < back else { return nil }
        defer { front += 1 }
        return elements[front]
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        if dequeBoundary == back { dequeSplit = front }
        guard front < back else { return nil }
        back -= 1
        return elements[back]
    }

    override func tryFoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while front < back {
            let item = elements[front]
            front += 1
            switch try folder(accumulated, item) {
            case .proceed(let next): accumulated = next
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        while front < back {
            back -= 1
            switch try folder(accumulated, elements[back]) {
            case .proceed(let next): accumulated = next
            case .stop(let stop): return .stop(stop)
            }
        }
        return .proceed(accumulated)
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (left, left) }
    override func lenImpl() throws(Panic) -> Swift.UInt { left }
    override var trustedLenImpl: Swift.Bool { true }
    override var accessImpl: Access { reading }
    override var sideEffectsImpl: Swift.Bool { false }
    override var inPlaceImpl: VecBuffer? { buffer }

    override func itemImpl(at index: Swift.UInt) throws(Panic) -> Item {
        elements[front + Swift.Int(index)]
    }

    /// `advance_by`: the elements passed over, which an owning one drops once it is past them. A
    /// deque's passes over its first slice, swaps, then passes over the second.
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if let boundary = dequeBoundary, count > Swift.UInt(boundary - front) {
            let first = Swift.UInt(boundary - front)
            _ = try passFront(first)
            dequeSplit = back
            return try passFront(count - first)
        }
        return try passFront(count)
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        if let boundary = dequeBoundary, count > Swift.UInt(back - boundary) {
            let second = Swift.UInt(back - boundary)
            _ = try passBack(second)
            dequeSplit = front
            return try passBack(count - second)
        }
        return try passBack(count)
    }

    /// Passes over as many as `count` from the front; what is left of `count`.
    func passFront(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let step = Swift.min(count, left)
        let passed = front..<(front + Swift.Int(step))
        front += Swift.Int(step)
        try dropped(passed)
        return count - step
    }

    /// Passes over as many as `count` from the back; what is left of `count`.
    func passBack(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        let step = Swift.min(count, left)
        let passed = (back - Swift.Int(step))..<back
        back -= Swift.Int(step)
        try dropped(passed)
        return count - step
    }
}

extension Elements {
    /// The empty state shared by the standard iterator types that implement `Default`.
    public enum Default: DefaultWitness {
        public typealias Value = Elements<Item>

        public static func `default`() throws(Panic) -> Elements<Item> {
            Elements([], .sequential)
        }
    }
}

extension Elements {
    func clonedEach<Element: CloneWitness>(
        _: Element.Type, at location: Location
    ) throws(Panic) -> Elements<Item> where Element.Value == Item {
        var cloned: [Item] = []
        cloned.reserveCapacity(back - front)
        for held in elements[front..<back] {
            do {
                cloned.append(try Element.clone(held, at: location))
            } catch let panic {
                if let dropItem {
                    Panics.unwinding(panic) { () throws(Panic) in
                        try Panics.dropAll(cloned, dropItem)
                    }
                }
                throw panic
            }
        }
        let made = Elements(cloned, reading).dropsAs(self)
        made.buffer = buffer
        made.direct = false
        return made
    }

    /// `SpecFromIter` of a vector's own `IntoIter`: the vector it was, kept where it has not
    /// advanced or holds at least half its cap, and otherwise its elements moved into a new one,
    /// which reserves for them.
    func collectedBack(_ growth: VecGrowth, _ buffer: VecBuffer) throws(Panic) -> Vec<Item> {
        let advanced = front != elements.startIndex
        let kept = Swift.Array(elements[front..<back])
        front = back
        guard let cap = buffer.cap, advanced, Swift.UInt(kept.count) < cap / 2 else {
            return Vec(elements: kept, growth: growth, cap: buffer.cap)
        }
        let vector = Vec<Item>(growth: growth)
        try vector.reserve(Swift.UInt(kept.count))
        vector.elements = kept
        return vector
    }

}

/// `iter::from_fn`: what the closure gives, until it gives `None`, and after.
public final class FromFn<Item>: Iter<Item> {
    let producer: () throws(Panic) -> Item?
    let remaking: Owning<Item?>?

    public init(_ producer: @escaping () throws(Panic) -> Item?) {
        self.producer = producer
        remaking = nil
    }

    public init(_ remaking: Owning<Item?>) {
        producer = { () throws(Panic) in try remaking.call() }
        self.remaking = remaking
    }

    /// The drop: the closure, where it owns a value with a destructor.
    override func dropImpl() throws(Panic) {
        if let remaking { try remaking.drop() } else { try dropClosure() }
    }

    override func nextImpl() throws(Panic) -> Item? { try producer() }
}

/// `iter::repeat`: a clone of the value, again and again. Skipping clones nothing, and it has
/// no end to count or to take the last of.
public final class Repeat<Item>: Iter<Item> {
    var value: Item
    var clone: (Item) throws(Panic) -> Item
    var reached: Reached

    /// How the repeat is reached: as itself, or through `Copied`, whose `count` and `last` call
    /// its own at their line, as Swift holds a copied iterator as the one it copies.
    enum Reached {
        case directly
        case copied
    }

    init(_ value: Item, _ clone: @escaping (Item) throws(Panic) -> Item, reached: Reached = .directly) {
        self.value = value
        self.clone = clone
        self.reached = reached
    }

    override func nextImpl() throws(Panic) -> Item? { try clone(value) }
    override func nextBackImpl() throws(Panic) -> Item? { try clone(value) }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }
    override var trustedLenImpl: Swift.Bool { true }
    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { 0 }
    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { 0 }
    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try clone(value) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try clone(value) }
    override func lastImpl(at location: Location) throws(Panic) -> Item? { try Panics.raise("iterator is infinite", at: location) }
    override func countImpl(at location: Location) throws(Panic) -> Swift.UInt { try Panics.raise("iterator is infinite", at: location) }

    override func countImpl() throws(Panic) -> Swift.UInt {
        switch reached {
        case .directly: return try super.countImpl()
        case .copied: return try count(at: StdLocations.current.iterators.copiedCountSource)
        }
    }

    override func lastImpl() throws(Panic) -> Item? {
        switch reached {
        case .directly: return try super.lastImpl()
        case .copied: return try last(at: StdLocations.current.iterators.copiedLastSource)
        }
    }

    override func copiedImpl() -> CopiedIter<Item> {
        CopiedIter(Repeat(value, clone, reached: .copied))
    }

    /// The drop: the value it repeats.
    override func dropImpl() throws(Panic) {
        try discard(value)
    }
}

/// `iter::repeat_n`: clones of the value, then the value itself last.
public final class RepeatN<Item>: Iter<Item> {
    var value: Item?
    var remaining: Swift.UInt
    var clone: (Item) throws(Panic) -> Item

    init(_ value: Item, _ count: Swift.UInt, _ clone: @escaping (Item) throws(Panic) -> Item) {
        self.value = count == 0 ? nil : value
        remaining = count
        self.clone = clone
    }

    /// `Default`'s, which holds nothing and so never clones.
    convenience init(empty: ()) {
        self.init(holding: nil, remaining: 0, clone: { (held: Item) throws(Panic) -> Item in held })
    }

    /// `value`, held or not, as many times as `remaining` says, each a clone made by `clone`.
    init(holding value: Item?, remaining: Swift.UInt, clone: @escaping (Item) throws(Panic) -> Item) {
        self.value = value
        self.remaining = remaining
        self.clone = clone
    }

    /// A clone's: `value`, as many times as `original` has left.
    convenience init(holding value: Item?, as original: RepeatN<Item>) {
        self.init(holding: value, remaining: original.remaining, clone: original.clone)
    }

    /// The value, which it no longer holds.
    private func taken() -> Item? {
        let held = value
        value = nil
        remaining = 0
        return held
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let held = value else { return nil }
        if remaining > 1 {
            let copy = try clone(held)
            remaining -= 1
            return copy
        }
        return taken()
    }

    override func nextBackImpl() throws(Panic) -> Item? { try next() }
    override func sizeHintImpl() throws(Panic) -> SizeHint { (remaining, remaining) }
    override func lenImpl() throws(Panic) -> Swift.UInt { remaining }
    override var trustedLenImpl: Swift.Bool { true }

    override func advanceByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt {
        guard value != nil else { return count }
        if count < remaining {
            remaining -= count
            return 0
        }
        let held = remaining
        if let left = taken() { try discard(left) }
        return count - held
    }

    /// The drop: the value, while it still holds it.
    override func dropImpl() throws(Panic) {
        if let left = taken() { try discard(left) }
    }

    override func advanceBackByImpl(_ count: Swift.UInt) throws(Panic) -> Swift.UInt { try advanceBy(count) }
    override func nthBackImpl(_ index: Swift.UInt) throws(Panic) -> Item? { try nth(index) }
    override func lastImpl() throws(Panic) -> Item? { taken() }
    override func countImpl() throws(Panic) -> Swift.UInt {
        let counted = remaining
        if let left = taken() { try discard(left) }
        return counted
    }

    override func rfoldImpl<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        try fold(initial, folder)
    }

    override func tryRfoldImpl<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        try tryFold(initial, folder)
    }
}

/// `iter::successors`: the first value, then what the closure makes of each, which it has
/// given up before the closure runs.
public final class Successors<Item>: Iter<Item> {
    var pending: Item?
    let successor: (Item) throws(Panic) -> Item?
    let remaking: Owning<Item, Item?>?

    public init(_ first: Item?, _ successor: @escaping (Item) throws(Panic) -> Item?) {
        pending = first
        self.successor = successor
        remaking = nil
    }

    public init(_ first: Item?, _ remaking: Owning<Item, Item?>) {
        pending = first
        successor = { (value: Item) throws(Panic) in try remaking.call(value) }
        self.remaking = remaking
    }

    override func nextImpl() throws(Panic) -> Item? {
        guard let current = pending else { return nil }
        pending = nil
        pending = try successor(current)
        return current
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        pending == nil ? (0, 0) : (1, nil)
    }

    /// The drop: the value it holds, then the closure, as its Rust type's fields drop.
    override func dropImpl() throws(Panic) {
        let left = pending
        pending = nil
        try Panics.withCleanup({ () throws(Panic) in if let left { try discard(left) } }) { () throws(Panic) in
            if let remaking { try remaking.drop() } else { try dropClosure() }
        }
    }
}

extension Iter {
    /// `iter::once`.
    public static func once(_ value: Item) -> Elements<Item> {
        Elements([value], .sequential)
    }

    /// `iter::empty`.
    public static func empty() -> Elements<Item> {
        Elements([], .sequential)
    }

    /// `iter::repeat`, cloning by `Cloning`.
    public static func `repeat`<Cloning: CloneWitness>(_ value: Item, _ cloning: Cloning.Type)
        -> Repeat<Item> where Cloning.Value == Item
    {
        Repeat(value) { (held: Item) throws(Panic) in
            try Cloning.clone(held, at: StdLocations.current.iterators.repeatNextClone)
        }
    }

    /// `iter::repeat_n`, cloning by `Cloning`.
    public static func repeatN<Cloning: CloneWitness>(
        _ value: Item, _ count: Swift.UInt, _ cloning: Cloning.Type
    ) -> RepeatN<Item> where Cloning.Value == Item {
        RepeatN(value, count) { (held: Item) throws(Panic) in
            try Cloning.clone(held, at: StdLocations.current.iterators.repeatNNextClone)
        }
    }

    /// `iter::repeat_n` of values with a destructor, which `dropItem` drops: the value at once
    /// where it is repeated no times.
    public static func repeatN<Cloning: CloneWitness>(
        _ value: Item, _ count: Swift.UInt, _ cloning: Cloning.Type,
        dropping dropItem: @escaping (Item) throws(Panic) -> Void
    ) throws(Panic) -> RepeatN<Item> where Cloning.Value == Item {
        if count == 0 { try dropItem(value) }
        return repeatN(value, count, cloning).dropping(dropItem)
    }
}

/// The items of a collection's iterator, taken when it was made, front to back: those of a hash
/// table in the order it iterates, of a tree in order. Its hint is exact where the Rust type's is,
/// and what a hash table gives up it drops as hashbrown's does.
public final class Listed<Item>: Iter<Item> {
    let items: [Item]
    let counted: Swift.Bool
    var front = 0
    var back: Swift.Int

    init(_ items: [Item], counted: Swift.Bool = true) {
        self.items = items
        self.counted = counted
        back = items.count
    }

    override var heldItems: [Item]? { Swift.Array(items[front..<back]) }

    override func nextImpl() throws(Panic) -> Item? {
        guard front < back else { return nil }
        defer { front += 1 }
        return items[front]
    }

    override func nextBackImpl() throws(Panic) -> Item? {
        guard front < back else { return nil }
        back -= 1
        return items[back]
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        guard counted else { return (0, nil) }
        let left = Swift.UInt(back - front)
        return (left, left)
    }

    /// The drop of what a hash table gives up: the items it still holds, in order, the rest
    /// undropped once one panics, as hashbrown's `RawIntoIter` drops them.
    override func dropImpl() throws(Panic) {
        let left = items[front..<back]
        front = back
        for item in left { try discard(item) }
    }
}
