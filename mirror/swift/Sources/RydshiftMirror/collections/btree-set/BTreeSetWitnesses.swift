extension BTreeSet {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = BTreeSet<Held>

        public static func fmt(_ value: BTreeSet<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let set = try DebugList(formatter, open: "{", close: "}", entries: StdLocations.current.iterators.debugSetEntriesNext)
            for (element, _) in value.map.pairs {
                try set.entry(DynDebug { (inner) throws(Panic) -> FmtResult in try Element.fmt(element, inner) })
            }
            return try set.finish()
        }
    }

    /// Equal lengths, then each element equal to the other's in its place, as the map's `eq` is.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held, Element.Other == Held {
        public typealias Value = BTreeSet<Held>
        public typealias Other = BTreeSet<Held>

        public static func eq(_ value: BTreeSet<Held>, _ other: BTreeSet<Held>, at location: Location) throws(Panic) -> Swift.Bool {
            try BTreeMap<Held, ()>.PartialEq<Element, Unit.PartialEq>.eq(
                value.map, other.map, at: StdLocations.current.collections.btreeMapEqElement)
        }
    }

    /// The elements compared in order, then the lengths.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Held, Element.Other == Held {
        public typealias Value = BTreeSet<Held>
        public typealias Other = BTreeSet<Held>

        public static func partialCmp(_ value: BTreeSet<Held>, _ other: BTreeSet<Held>, at location: Location) throws(Panic) -> Ordering? {
            let left = value.map.pairs
            let right = other.map.pairs
            for (mine, theirs) in zip(left, right) {
                let ordering = try Element.partialCmp(
                    mine.0, theirs.0, at: StdLocations.current.collections.btreeMapPartialCmpKey)
                if ordering != .Equal { return ordering }
            }
            return Ordering.of(left.count, right.count)
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = BTreeSet<Held>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: BTreeSet<Held>, _ other: BTreeSet<Held>) throws(Panic) -> Ordering {
            let left = value.map.pairs
            let right = other.map.pairs
            for (mine, theirs) in zip(left, right) {
                let ordering = try Element.cmp(mine.0, theirs.0)
                if ordering != .Equal { return ordering }
            }
            return Ordering.of(left.count, right.count)
        }
    }

    /// Its length, then each element, in order.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = BTreeSet<Held>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: BTreeSet<Held>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for (element, _) in value.map.pairs { try Element.hash(element, state, hashing) }
        }
    }

    /// A set of the same shape, its elements cloned in order.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == Held {
        public typealias Value = BTreeSet<Held>

        public static func clone(_ value: BTreeSet<Held>, at location: Location) throws(Panic) -> BTreeSet<Held> {
            BTreeSet(try BTreeMap<Held, ()>.Clone<Element, Copied<()>>.clone(
                value.map, at: StdLocations.current.collections.btreeMapCloneLeafKey))
        }
    }

    public enum Default<Ordered: OrdWitness, Glue: DropGlue>: DefaultWitness
    where Ordered.Value == Held, Glue.Value == Held {
        public typealias Value = BTreeSet<Held>

        public static func `default`() throws(Panic) -> BTreeSet<Held> {
            BTreeSet.new(Ordered.self, EntryDrops(key: Glue.drop, value: nil))
        }
    }
}
