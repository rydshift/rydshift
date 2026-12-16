/// `extract_if` of a hash map, and of the set that holds its elements as a map's keys: the
/// buckets asked about in the order the table iterates, each emptied where the closure picks it.
/// Emptying one moves no other, so the order is the one the table had when it was made.
public final class HashExtractIf<Item>: Iter<Item> {
    let indices: [Swift.Int]
    var position = 0
    /// What it takes out of the bucket at an index, where the closure picks it.
    let taken: (Swift.Int) throws(Panic) -> Item?

    init(_ indices: [Swift.Int], _ taken: @escaping (Swift.Int) throws(Panic) -> Item?) {
        self.indices = indices
        self.taken = taken
    }

    override func nextImpl() throws(Panic) -> Item? {
        while position < indices.count {
            let index = indices[position]
            position += 1
            if let item = try taken(index) { return item }
        }
        return nil
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint {
        (0, Swift.UInt(indices.count - position))
    }

    /// `ExtractIf { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = HashExtractIf<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("ExtractIf")).finishNonExhaustive()
        }
    }
}

extension HashMap {
    func extracting<Item>(
        _ picks: @escaping (Swift.Int, Location) throws(Panic) -> Swift.Bool,
        _ called: Location, _ item: @escaping ((MapKey, Payload)) -> Item
    ) -> HashExtractIf<Item> {
        HashExtractIf(table.fullIndices()) { (index: Swift.Int) throws(Panic) -> Item? in
            guard try picks(index, called) else { return nil }
            defer { self.wrote() }
            let removed = self.table.erase(index)
            return item((removed.key, removed.value))
        }
    }

    /// `extract_if`, the closure lent each value to change.
    public func extractIf(_ pick: @escaping (MapKey, MutRef<Payload>) throws(Panic) -> Swift.Bool)
        -> HashExtractIf<(MapKey, Payload)>
    {
        extracting({ (index: Swift.Int, _: Location) throws(Panic) in
            try pick(self.table.item(index).key, self.place(index))
        }, StdLocations.current.iterators.hashMapExtractIfNextCalled) { $0 }
    }

    /// `extract_if` of values that are objects, which a `&mut` of is the object.
    public func extractIfValue(_ pick: @escaping (MapKey, Payload) throws(Panic) -> Swift.Bool)
        -> HashExtractIf<(MapKey, Payload)>
    {
        extracting({ (index: Swift.Int, _: Location) throws(Panic) in
            let entry = self.table.item(index)
            return try pick(entry.key, entry.value)
        }, StdLocations.current.iterators.hashMapExtractIfNextCalled) { $0 }
    }

    /// `extract_if` of a closure that tracks its caller, handed the line of `ExtractIf::next`.
    public func extractIf(_ pick: @escaping (MapKey, MutRef<Payload>, Location, Location) throws(Panic) -> Swift.Bool)
        -> HashExtractIf<(MapKey, Payload)>
    {
        extracting({ (index: Swift.Int, called: Location) throws(Panic) in
            try pick(self.table.item(index).key, self.place(index), called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.hashMapExtractIfNextCalled) { $0 }
    }

    public func extractIfValue(_ pick: @escaping (MapKey, Payload, Location, Location) throws(Panic) -> Swift.Bool)
        -> HashExtractIf<(MapKey, Payload)>
    {
        extracting({ (index: Swift.Int, called: Location) throws(Panic) in
            let entry = self.table.item(index)
            return try pick(entry.key, entry.value, called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.hashMapExtractIfNextCalled) { $0 }
    }
}

extension HashSet {
    /// `extract_if`, of the map that holds the set's elements as its keys.
    public func extractIf(_ pick: @escaping (Held) throws(Panic) -> Swift.Bool) -> HashExtractIf<Held> {
        map.extracting({ (index: Swift.Int, _: Location) throws(Panic) in
            try pick(self.map.table.item(index).key)
        }, StdLocations.current.iterators.hashSetExtractIfNextCalled) { $0.0 }
    }

    public func extractIf(_ pick: @escaping (Held, Location, Location) throws(Panic) -> Swift.Bool) -> HashExtractIf<Held> {
        map.extracting({ (index: Swift.Int, called: Location) throws(Panic) in
            try pick(self.map.table.item(index).key, called, StdLocations.current.library.fnMutCallMut)
        }, StdLocations.current.iterators.hashSetExtractIfNextCalled) { $0.0 }
    }
}
