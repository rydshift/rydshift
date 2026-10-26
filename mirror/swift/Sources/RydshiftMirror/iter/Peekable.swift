/// `Peekable`: the item `peek` took from the source, which `next` gives before the source's.
public final class Peekable<Item>: Iter<Item> {
    let source: Iter<Item>
    /// What was peeked at: none where nothing was, and none inside where the source had ended.
    var peeked: Item??

    init(_ source: Iter<Item>) {
        self.source = source
    }

    public func peek() throws(Panic) -> Item? {
        if let held = peeked { return held }
        let value = try source.next()
        peeked = .some(value)
        return value
    }

    override public func next() throws(Panic) -> Item? {
        guard let held = peeked else { return try source.next() }
        peeked = nil
        return held
    }

    /// The next item where `predicate` holds of it, which is put back otherwise.
    public func nextIf(_ predicate: (Item) throws(Panic) -> Swift.Bool) throws(Panic) -> Item? {
        let value = try next()
        if let matched = value, try predicate(matched) { return matched }
        peeked = .some(value)
        return nil
    }

    /// The next item where it equals `expected`, by `Compared`.
    public func nextIfEq<Compared: PartialEqWitness>(_ expected: Compared.Other, _ compared: Compared.Type)
        throws(Panic) -> Item? where Compared.Value == Item
    {
        try nextIf { (next: Item) throws(Panic) in try Compared.eq(next, expected) }
    }

    /// As Rust's: an end it peeked at ends it from the back too.
    override public func nextBack() throws(Panic) -> Item? {
        switch peeked {
        case .some(.some(let held)):
            if let value = try source.nextBack() { return value }
            peeked = nil
            return held
        case .some(.none): return nil
        case .none: return try source.nextBack()
        }
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        switch peeked {
        case .some(.none):
            peeked = nil
            return nil
        case .some(.some(let held)):
            peeked = nil
            return index == 0 ? held : try source.nth(index - 1)
        case .none: return try source.nth(index)
        }
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        let held: Swift.UInt
        switch peeked {
        case .some(.none): return (0, 0)
        case .some(.some): held = 1
        case .none: held = 0
        }
        let (lower, upper) = try source.sizeHint()
        return (saturatingAdd(lower, held), upper.flatMap { (bound: Swift.UInt) in checkedAdd(bound, held) })
    }
}

/// What `flatten` and `flat_map` share, as Rust's `FlattenCompat`: a fused source, each of its
/// items made an iterator by `into`, and the inner iterators at the front and the back, each let
/// go of once it ends.
public final class FlattenIter<Source, Item>: Iter<Item> {
    var source: Iter<Source>?
    let into: (Source) throws(Panic) -> Iter<Item>
    /// How many items every one of the source's holds, where each is an array of one length.
    let fixed: Swift.UInt?
    var front: Iter<Item>?
    var back: Iter<Item>?

    init(_ source: Iter<Source>, _ into: @escaping (Source) throws(Panic) -> Iter<Item>, fixed: Swift.UInt?) {
        self.source = source
        self.into = into
        self.fixed = fixed
    }

    /// The source's next item from `end`, through its fuse.
    private func pull(_ end: End) throws(Panic) -> Source? {
        guard let running = source else { return nil }
        let value: Source?
        switch end {
        case .front: value = try running.next()
        case .back: value = try running.nextBack()
        }
        if value == nil { source = nil }
        return value
    }

    override public func next() throws(Panic) -> Item? {
        while true {
            if let inner = front {
                if let value = try inner.next() { return value }
                front = nil
            }
            guard let item = try pull(.front) else {
                guard let inner = back else { return nil }
                if let value = try inner.next() { return value }
                back = nil
                return nil
            }
            front = try into(item)
        }
    }

    override public func nextBack() throws(Panic) -> Item? {
        while true {
            if let inner = back {
                if let value = try inner.nextBack() { return value }
                back = nil
            }
            guard let item = try pull(.back) else {
                guard let inner = front else { return nil }
                if let value = try inner.nextBack() { return value }
                front = nil
                return nil
            }
            back = try into(item)
        }
    }

    /// What the inner iterators hold, and, where every item of the source is an array of one
    /// length, what the source's items will hold.
    override public func sizeHint() throws(Panic) -> SizeHint {
        let (frontLower, frontUpper) = try front?.sizeHint() ?? (0, 0)
        let (backLower, backUpper) = try back?.sizeHint() ?? (0, 0)
        let lower = saturatingAdd(frontLower, backLower)
        var inner: Swift.UInt? = nil
        if let frontBound = frontUpper, let backBound = backUpper {
            inner = checkedAdd(frontBound, backBound)
        }
        let (sourceLower, sourceUpper) = try source?.sizeHint() ?? (0, 0)
        if let length = fixed {
            let (spread, overflow) = sourceLower.multipliedReportingOverflow(by: length)
            var upper: Swift.UInt? = nil
            if let innerBound = inner, let sourceBound = sourceUpper {
                let (held, beyond) = sourceBound.multipliedReportingOverflow(by: length)
                upper = beyond ? nil : checkedAdd(innerBound, held)
            }
            return (saturatingAdd(overflow ? Swift.UInt.max : spread, lower), upper)
        }
        return (lower, sourceLower == 0 && sourceUpper == 0 ? inner : nil)
    }
}

/// Which end of an iterator is stepped.
enum End {
    case front
    case back
}
