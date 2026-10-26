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

    /// What was peeked at, which it no longer holds.
    private func taken() -> Item?? {
        let held = peeked
        peeked = nil
        return held
    }

    override public func next() throws(Panic) -> Item? {
        guard let held = taken() else { return try source.next() }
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

    override public func count() throws(Panic) -> Swift.UInt {
        switch taken() {
        case .some(.none): return 0
        case .some(.some): return try Integer<Swift.UInt>.add(1, try source.count())
        case .none: return try source.count()
        }
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> Item? {
        switch taken() {
        case .some(.none): return nil
        case .some(.some(let held)): return index == 0 ? held : try source.nth(index - 1)
        case .none: return try source.nth(index)
        }
    }

    override public func last() throws(Panic) -> Item? {
        let held: Item?
        switch taken() {
        case .some(.none): return nil
        case .some(.some(let value)): held = value
        case .none: held = nil
        }
        return try source.last() ?? held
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

    override public var trustedLen: Swift.Bool { source.trustedLen }

    override public func tryFold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        var accumulated = initial
        switch taken() {
        case .some(.none): return .proceed(accumulated)
        case .some(.some(let held)):
            switch try folder(accumulated, held) {
            case .proceed(let folded): accumulated = folded
            case .stop(let stop): return .stop(stop)
            }
        case .none: break
        }
        return try source.tryFold(accumulated, folder)
    }

    override public func fold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        var accumulated = initial
        switch peeked {
        case .some(.none): return accumulated
        case .some(.some(let held)): accumulated = try folder(accumulated, held)
        case .none: break
        }
        return try source.fold(accumulated, folder)
    }

    /// As Rust's: the peeked item comes last from the back, and once it is given the end it
    /// stands for stays.
    override public func nextBack() throws(Panic) -> Item? {
        switch peeked {
        case .some(.some(let held)):
            if let value = try source.nextBack() { return value }
            peeked = .some(nil)
            return held
        case .some(.none): return nil
        case .none: return try source.nextBack()
        }
    }

    override public func tryRfold<Accumulated, Stop>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Flow<Accumulated, Stop>
    ) throws(Panic) -> Flow<Accumulated, Stop> {
        switch taken() {
        case .some(.none): return .proceed(initial)
        case .some(.some(let held)):
            switch try source.tryRfold(initial, folder) {
            case .proceed(let accumulated): return try folder(accumulated, held)
            case .stop(let stop):
                peeked = .some(held)
                return .stop(stop)
            }
        case .none: return try source.tryRfold(initial, folder)
        }
    }

    override public func rfold<Accumulated>(
        _ initial: Accumulated, _ folder: (Accumulated, Item) throws(Panic) -> Accumulated
    ) throws(Panic) -> Accumulated {
        switch peeked {
        case .some(.none): return initial
        case .some(.some(let held)): return try folder(try source.rfold(initial, folder), held)
        case .none: return try source.rfold(initial, folder)
        }
    }
}
