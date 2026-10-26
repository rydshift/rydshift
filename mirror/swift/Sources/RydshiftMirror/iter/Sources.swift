/// The elements of an array, a vector or a slice, from both ends: what `iter` lends of a slice
/// and `into_iter` gives up of an array or a vector.
public final class Elements<Item>: Iter<Item> {
    let elements: ArraySlice<Item>
    var front: Swift.Int
    var back: Swift.Int

    public init(_ elements: ArraySlice<Item>) {
        self.elements = elements
        front = elements.startIndex
        back = elements.endIndex
    }

    public convenience init(_ elements: [Item]) {
        self.init(elements[...])
    }

    /// What an `Option` gives up: its payload, where it has one.
    public convenience init(optional: Item?) {
        self.init(optional.map { (payload: Item) in [payload] } ?? [])
    }

    override public func next() throws(Panic) -> Item? {
        guard front < back else { return nil }
        defer { front += 1 }
        return elements[front]
    }

    override public func nextBack() throws(Panic) -> Item? {
        guard front < back else { return nil }
        back -= 1
        return elements[back]
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        let left = Swift.UInt(back - front)
        return (left, left)
    }

    override public func len() throws(Panic) -> Swift.UInt {
        Swift.UInt(back - front)
    }

    /// As Rust's: it steps past the items it skips without reading them.
    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard index < Swift.UInt(back - front) else {
            front = back
            return nil
        }
        front += Swift.Int(index)
        return try next()
    }

    override public func nthBack(_ index: Swift.UInt) throws(Panic) -> Item? {
        guard index < Swift.UInt(back - front) else {
            back = front
            return nil
        }
        back -= Swift.Int(index)
        return try nextBack()
    }
}

/// `iter::from_fn`: what the closure gives, until it gives `None`, and after.
public final class FromFn<Item>: Iter<Item> {
    let producer: () throws(Panic) -> Item?

    public init(_ producer: @escaping () throws(Panic) -> Item?) {
        self.producer = producer
    }

    override public func next() throws(Panic) -> Item? { try producer() }
}

/// `iter::repeat`: a clone of the value, again and again.
public final class Repeat<Item>: Iter<Item> {
    let value: Item
    let clone: (Item) throws(Panic) -> Item

    init(_ value: Item, _ clone: @escaping (Item) throws(Panic) -> Item) {
        self.value = value
        self.clone = clone
    }

    override public func next() throws(Panic) -> Item? { try clone(value) }
    override public func nextBack() throws(Panic) -> Item? { try clone(value) }
    override public func sizeHint() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }
}

/// `iter::repeat_n`: clones of the value, then the value itself last.
public final class RepeatN<Item>: Iter<Item> {
    var value: Item?
    var remaining: Swift.UInt
    let clone: (Item) throws(Panic) -> Item

    init(_ value: Item, _ count: Swift.UInt, _ clone: @escaping (Item) throws(Panic) -> Item) {
        self.value = count == 0 ? nil : value
        remaining = count
        self.clone = clone
    }

    override public func next() throws(Panic) -> Item? {
        guard let held = value else { return nil }
        remaining -= 1
        if remaining > 0 { return try clone(held) }
        value = nil
        return held
    }

    override public func nextBack() throws(Panic) -> Item? { try next() }
    override public func sizeHint() throws(Panic) -> SizeHint { (remaining, remaining) }
    override public func len() throws(Panic) -> Swift.UInt { remaining }
}

/// `iter::successors`: the first value, then what the closure makes of each.
public final class Successors<Item>: Iter<Item> {
    var pending: Item?
    let successor: (Item) throws(Panic) -> Item?

    public init(_ first: Item?, _ successor: @escaping (Item) throws(Panic) -> Item?) {
        pending = first
        self.successor = successor
    }

    override public func next() throws(Panic) -> Item? {
        guard let current = pending else { return nil }
        pending = try successor(current)
        return current
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        pending == nil ? (0, 0) : (1, nil)
    }
}

extension Iter {
    /// `iter::once`.
    public static func once(_ value: Item) -> Elements<Item> {
        Elements([value])
    }

    /// `iter::empty`.
    public static func empty() -> Elements<Item> {
        Elements([])
    }

    /// `iter::repeat`, cloning by `Cloning`.
    public static func `repeat`<Cloning: CloneWitness>(_ value: Item, _ cloning: Cloning.Type)
        -> Repeat<Item> where Cloning.Value == Item
    {
        Repeat(value) { (held: Item) throws(Panic) in try Cloning.clone(held) }
    }

    /// `iter::repeat_n`, cloning by `Cloning`.
    public static func repeatN<Cloning: CloneWitness>(
        _ value: Item, _ count: Swift.UInt, _ cloning: Cloning.Type
    ) -> RepeatN<Item> where Cloning.Value == Item {
        RepeatN(value, count) { (held: Item) throws(Panic) in try Cloning.clone(held) }
    }
}
