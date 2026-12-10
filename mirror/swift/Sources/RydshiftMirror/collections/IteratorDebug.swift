/// The `Debug` of the iterators of the collections and of a `Result`, as Rust's writes each: the
/// items a map's or a set's still holds as a list, a B-tree set's range as the pairs of the map it
/// stands on, a deque's what each of its two slices' iterators has left, and a result's the item
/// it still holds.

/// What `value` still holds, which a collection's iterator has as a list.
func held<Item>(_ value: Iter<Item>) -> [Item] {
    guard let items = value.heldItems else {
        fatalError("rydshift: the `Debug` of a collection's iterator that holds no list")
    }
    return items
}

/// `(key, value)`, as a tuple writes itself.
public enum PairDebug<Key: DebugWitness, Paired: DebugWitness>: DebugWitness {
    public typealias Value = (Key.Value, Paired.Value)

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let tuple = try DebugTuple(formatter, Str(""))
        try tuple.field(debugValue(value.0, Key.self))
        try tuple.field(debugValue(value.1, Paired.self))
        return try tuple.finish()
    }
}

/// The items a map's or a set's iterator still holds, as a list.
public enum ListedDebug<Item, Element: DebugWitness>: DebugWitness where Element.Value == Item {
    public typealias Value = Iter<Item>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try DebugList.entries(formatter, held(value), Element.self)
    }
}

/// The pairs a map's iterator still holds, as a list of tuples.
public enum EntriesDebug<Key: DebugWitness, Paired: DebugWitness>: DebugWitness {
    public typealias Value = Iter<(Key.Value, Paired.Value)>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try DebugList.entries(formatter, held(value), PairDebug<Key, Paired>.self)
    }
}

/// `Iter(list)`: a B-tree set's iterator writes itself as a slice's does.
public enum TupleListedDebug<Item, Element: DebugWitness>: DebugWitness where Element.Value == Item {
    public typealias Value = Iter<Item>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let tuple = try DebugTuple(formatter, Str("Iter"))
        try tuple.field(debugValue(value, ListedDebug<Item, Element>.self))
        return try tuple.finish()
    }
}

/// `SetValZST`, the value a B-tree set's map holds beside each of its items.
enum SetValueDebug: DebugWitness {
    typealias Value = ()

    static func fmt(_ value: (), _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.writeStr(Str("SetValZST"))
    }
}

/// `Range { iter: [(item, SetValZST), ..] }`: a set's range writes the range of its map.
public enum SetRangeDebug<Item, Element: DebugWitness>: DebugWitness where Element.Value == Item {
    public typealias Value = Iter<Item>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let pairs = held(value).map { (item: Item) in (item, ()) }
        return try Formatter.debugStruct(
            formatter, Str("Range"),
            [
                (Str("iter"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                    try DebugList.entries(inner, pairs, PairDebug<Element, SetValueDebug>.self)
                })
            ])
    }
}

extension MapHalf {
    /// The keys or the values its entries still hold, as a list.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = MapHalf<Key, Payload, Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, held(value.entries).map(value.half), Element.self)
        }
    }
}

/// What a hash set's lazy operation would still give, as a clone of it would: the elements it has
/// left of each set, those a test keeps of them.
func operationLeft<Element>(_ operation: Iter<Element>?) throws(Panic) -> [Element] {
    guard let operation else { return [] }
    if let filtered = operation as? FilterIter<Element> {
        var kept: [Element] = []
        for item in try operationLeft(filtered.source) where try filtered.predicate(item) {
            kept.append(item)
        }
        return kept
    }
    if let chained = operation as? ChainIter<Element> {
        return try operationLeft(chained.first) + operationLeft(chained.second)
    }
    return held(operation)
}

/// A hash set's `Difference`, `Intersection`, `Union` and `SymmetricDifference`: what it would
/// still give, as a list.
public enum HashSetOperationDebug<Item, Element: DebugWitness>: DebugWitness where Element.Value == Item {
    public typealias Value = Iter<Item>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try DebugList.entries(formatter, try operationLeft(value), Element.self)
    }
}

extension Elements {
    /// `name { inner: Some(item) }`: a result's iterator, of the item it still holds.
    func debugResult<Element: DebugWitness>(
        _ name: StaticString, _ formatter: Formatter, _ element: Element.Type
    ) throws(Panic) -> FmtResult where Element.Value == Item {
        let first: Item? = front < back ? elements[front] : nil
        return try Formatter.debugStruct(
            formatter, Str(name), [(Str("inner"), debugValue(first, Option<Item>.Debug<Element>.self))])
    }

    public enum ResultIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugResult("Iter", formatter, Element.self)
        }
    }

    public enum ResultIntoIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugResult("IntoIter", formatter, Element.self)
        }
    }

    /// A deque's `Iter(first, second)`: what each of its two slices' iterators has left.
    public enum DequeIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let split = value.dequeBoundary ?? value.back
            let tuple = try DebugTuple(formatter, Str("Iter"))
            try tuple.field(debugValue(value.elements[value.front..<split], Slices<Item>.Debug<Element>.self))
            try tuple.field(debugValue(value.elements[split..<value.back], Slices<Item>.Debug<Element>.self))
            return try tuple.finish()
        }
    }
}

extension CharEscapeDebug {
    /// `EscapeDebug(EscapeIterInner('..'))`: what its `Display` writes, quoted.
    public enum Debug: DebugWitness {
        public typealias Value = CharEscapeDebug

        public static func fmt(_ value: CharEscapeDebug, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let quoted = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let iterInner = try DebugTuple(inner, Str("EscapeIterInner"))
                try iterInner.field(DynDebug { (written: Formatter) throws(Panic) -> FmtResult in
                    guard case .ok = try written.writeStr(Str("'")) else { return .err(FmtError()) }
                    guard case .ok = try Display.fmt(value, written) else { return .err(FmtError()) }
                    return try written.writeStr(Str("'"))
                })
                return try iterInner.finish()
            }
            let tuple = try DebugTuple(formatter, Str("EscapeDebug"))
            try tuple.field(quoted)
            return try tuple.finish()
        }
    }
}

/// `Name { iter: [(item, SetValZST), ..] }` of what a B-tree set gives up by value, as its map's
/// `IntoIter` writes.
public enum SetIntoIterDebug<Item, Element: DebugWitness>: DebugWitness where Element.Value == Item {
    public typealias Value = Iter<Item>

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        let pairs = held(value).map { (item: Item) in (item, ()) }
        return try Formatter.debugStruct(
            formatter, Str("IntoIter"),
            [
                (Str("iter"), DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                    try DebugList.entries(inner, pairs, PairDebug<Element, SetValueDebug>.self)
                })
            ])
    }
}

extension Elements {
    public enum ResultIterMutDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugResult("IterMut", formatter, Element.self)
        }
    }

    public enum OptionIterMutDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let first: Item? = value.front < value.back ? value.elements[value.front] : nil
            return try debugOptionIterator("IterMut", first, Element.self, formatter)
        }
    }

    /// A deque's `IterMut(first, second)`.
    public enum DequeIterMutDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let split = value.dequeBoundary ?? value.back
            let tuple = try DebugTuple(formatter, Str("IterMut"))
            try tuple.field(debugValue(value.elements[value.front..<split], Slices<Item>.Debug<Element>.self))
            try tuple.field(debugValue(value.elements[split..<value.back], Slices<Item>.Debug<Element>.self))
            return try tuple.finish()
        }
    }

    /// `Drain(list)`: what a vector's drain still holds.
    public enum VecDrainDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debugTuple("Drain", formatter, Element.self)
        }
    }

    /// `Drain { iter: Drain(list) }`: a heap's drain writes the vector's drain it is.
    public enum HeapDrainDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(formatter, Str("Drain"), [(Str("iter"), debugValue(value, VecDrainDebug<Element>.self))])
        }
    }
}

extension Chars {
    /// `Drain("..")`: what a string's drain has left of its text.
    public enum DrainDebug: DebugWitness {
        public typealias Value = Chars

        public static func fmt(_ value: Chars, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let tuple = try DebugTuple(formatter, Str("Drain"))
            try tuple.field(debugValue(Str(bytes: value.bytes[value.front..<value.back]), Str.Debug.self))
            return try tuple.finish()
        }
    }
}

extension DequeDrain {
    /// `Drain(drain_len, idx, tail_len, remaining)`: what a deque's drain keeps of where it is.
    public enum Debug: DebugWitness {
        public typealias Value = DequeDrain<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let tuple = try DebugTuple(formatter, Str("Drain"))
            for count in [value.drainLength, value.index, value.tailLength, value.remaining] {
                try tuple.field(debugValue(Swift.UInt(count), Integer<Swift.UInt>.Debug.self))
            }
            return try tuple.finish()
        }
    }
}
