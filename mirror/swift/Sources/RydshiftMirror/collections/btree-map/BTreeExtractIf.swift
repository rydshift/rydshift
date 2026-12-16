/// `extract_if` of a tree map, and of the set it holds the elements of: the tree searched for the
/// range's start once, then each pair stepped to from there, checked against the range's end by
/// `PartialOrd`, handed to the closure and taken out where it picks it, as `ExtractIfInner` does.
public final class BTreeExtractIf<Item>: Iter<Item> {
    /// The next item it takes, or nil once it has ended.
    let step: () throws(Panic) -> Item?
    /// The item it would ask about next, and how many pairs the map still has.
    let peek: () -> Item?
    let remaining: () -> Swift.Int
    /// What drops the range it holds, which it drops with it.
    let dropRange: (() throws(Panic) -> Void)?

    init(
        _ step: @escaping () throws(Panic) -> Item?, _ peek: @escaping () -> Item?,
        _ remaining: @escaping () -> Swift.Int, _ dropRange: (() throws(Panic) -> Void)?
    ) {
        self.step = step
        self.peek = peek
        self.remaining = remaining
        self.dropRange = dropRange
    }

    override func nextImpl() throws(Panic) -> Item? { try step() }

    override func dropImpl() throws(Panic) { try dropRange?() }

    /// What the map has, of which any may be left: Rust's counts those it kept, too.
    override func sizeHintImpl() throws(Panic) -> SizeHint { (0, Swift.UInt(remaining())) }

    /// `ExtractIf { peek, .. }`: the pair it would ask about next, or the key of a set's.
    public enum Debug<Peeked: DebugWitness>: DebugWitness where Peeked.Value == Item {
        public typealias Value = BTreeExtractIf<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("ExtractIf"))
                .field("peek", debugValue(value.peek(), Option<Item>.Debug<Peeked>.self))
                .finishNonExhaustive()
        }
    }
}

extension BTreeMap {
    func extracting<Ordered: PartialOrdWitness, Item>(
        _ start: Bound<MapKey>, _ end: Bound<MapKey>, _ ordered: Ordered.Type,
        _ picks: @escaping (TreeHandle<MapKey, Payload>, Location) throws(Panic) -> Swift.Bool,
        _ called: Location, _ item: @escaping (MapKey, Payload) -> Item,
        _ dropRange: (() throws(Panic) -> Void)?
    ) throws(Panic) -> BTreeExtractIf<Item> where Ordered.Value == MapKey, Ordered.Other == MapKey {
        let compareBound = { (sought: MapKey, stored: MapKey) throws(Panic) in try self.compare(sought, stored) }
        var edge = try root?.lowerBound(BTreeMap.searchBound(start), compareBound)
        let step = { () throws(Panic) -> Item? in
            while let current = edge {
                // The edge is taken while the end is compared and the closure runs, so either
                // panicking ends the iteration.
                edge = nil
                guard let kv = current.nextKv() else { return nil }
                let within: Swift.Bool
                switch end {
                case .Included(let last): within = try Ordered.le(kv.key, last, at: StdLocations.current.collections.btreeExtractIfEndLe)
                case .Excluded(let last): within = try Ordered.lt(kv.key, last, at: StdLocations.current.collections.btreeExtractIfEndLt)
                case .Unbounded: within = true
                }
                guard within else { return nil }
                if try picks(kv, called) {
                    defer { self.wrote() }
                    let removed = self.remove(at: kv)
                    edge = removed.position
                    return item(removed.key, removed.value)
                }
                edge = kv.nextLeafEdge()
            }
            return nil
        }
        let peek = { () -> Item? in
            guard let kv = edge?.nextKv() else { return nil }
            return item(kv.key, kv.value)
        }
        return BTreeExtractIf(step, peek, { self.length }, dropRange)
    }

    /// `extract_if`, the closure lent each value to change.
    public func extractIf<Ordered: PartialOrdWitness>(
        _ start: Bound<MapKey>, _ end: Bound<MapKey>,
        _ pick: @escaping (MapKey, MutRef<Payload>) throws(Panic) -> Swift.Bool, _ ordered: Ordered.Type,
        _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<(MapKey, Payload)> where Ordered.Value == MapKey, Ordered.Other == MapKey {
        try extracting(start, end, ordered, { (kv: TreeHandle<MapKey, Payload>, _: Location) throws(Panic) in
            try pick(kv.key, self.place(kv))
        }, StdLocations.current.iterators.btreeMapExtractIfNextCalled, { ($0, $1) }, dropRange)
    }

    /// `extract_if` of values that are objects, which a `&mut` of is the object.
    public func extractIfValue<Ordered: PartialOrdWitness>(
        _ start: Bound<MapKey>, _ end: Bound<MapKey>,
        _ pick: @escaping (MapKey, Payload) throws(Panic) -> Swift.Bool, _ ordered: Ordered.Type,
        _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<(MapKey, Payload)> where Ordered.Value == MapKey, Ordered.Other == MapKey {
        try extracting(start, end, ordered, { (kv: TreeHandle<MapKey, Payload>, _: Location) throws(Panic) in
            try pick(kv.key, kv.value)
        }, StdLocations.current.iterators.btreeMapExtractIfNextCalled, { ($0, $1) }, dropRange)
    }

    /// `extract_if` of a closure that tracks its caller, handed the line of `ExtractIf::next`.
    public func extractIf<Ordered: PartialOrdWitness>(
        _ start: Bound<MapKey>, _ end: Bound<MapKey>,
        _ pick: @escaping (MapKey, MutRef<Payload>, Location, Location) throws(Panic) -> Swift.Bool, _ ordered: Ordered.Type,
        _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<(MapKey, Payload)> where Ordered.Value == MapKey, Ordered.Other == MapKey {
        try extracting(start, end, ordered, { (kv: TreeHandle<MapKey, Payload>, called: Location) throws(Panic) in
            try pick(kv.key, self.place(kv), called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.btreeMapExtractIfNextCalled, { ($0, $1) }, dropRange)
    }

    public func extractIfValue<Ordered: PartialOrdWitness>(
        _ start: Bound<MapKey>, _ end: Bound<MapKey>,
        _ pick: @escaping (MapKey, Payload, Location, Location) throws(Panic) -> Swift.Bool, _ ordered: Ordered.Type,
        _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<(MapKey, Payload)> where Ordered.Value == MapKey, Ordered.Other == MapKey {
        try extracting(start, end, ordered, { (kv: TreeHandle<MapKey, Payload>, called: Location) throws(Panic) in
            try pick(kv.key, kv.value, called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.btreeMapExtractIfNextCalled, { ($0, $1) }, dropRange)
    }
}

extension BTreeSet {
    /// `extract_if`, of the map that holds the set's elements as its keys.
    public func extractIf<Ordered: PartialOrdWitness>(
        _ start: Bound<Held>, _ end: Bound<Held>, _ pick: @escaping (Held) throws(Panic) -> Swift.Bool,
        _ ordered: Ordered.Type, _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<Held> where Ordered.Value == Held, Ordered.Other == Held {
        try map.extracting(start, end, ordered, { (kv: TreeHandle<Held, ()>, _: Location) throws(Panic) in
            try pick(kv.key)
        }, StdLocations.current.iterators.btreeSetExtractIfNextCalled, { (key: Held, _: ()) in key }, dropRange)
    }

    public func extractIf<Ordered: PartialOrdWitness>(
        _ start: Bound<Held>, _ end: Bound<Held>, _ pick: @escaping (Held, Location, Location) throws(Panic) -> Swift.Bool,
        _ ordered: Ordered.Type, _ dropRange: (() throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BTreeExtractIf<Held> where Ordered.Value == Held, Ordered.Other == Held {
        try map.extracting(start, end, ordered, { (kv: TreeHandle<Held, ()>, called: Location) throws(Panic) in
            try pick(kv.key, called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.btreeSetExtractIfNextCalled, { (key: Held, _: ()) in key }, dropRange)
    }
}
