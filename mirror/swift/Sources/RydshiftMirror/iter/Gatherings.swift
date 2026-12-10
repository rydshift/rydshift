// `FromIterator` of the collections of `std::collections`, as witnesses generic code is handed:
// each built as a call that collects into it builds it, with what it orders or hashes its items
// by, and the layout it sorts by or grows by, as types; and of an option or a result of what
// another such witness builds.

extension VecDeque {
    /// `FromIterator<T>` of a deque: a vector of the items, as a ring, which grows by the layout
    /// of its elements `Items` gives.
    public enum FromIterator<Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = VecDeque<Held>
        public typealias Item = Held

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> VecDeque<Held> where Witness0.Value == Iterable, Witness0.Item == Held
        {
            try VecDeque<Held>.gathered(try madeIterator(iterable, witness0), VecGrowth(Items.self))
        }
    }
}

extension BinaryHeap {
    /// `FromIterator<T>` of a heap: a vector gathered from the items, then rebuilt as a heap.
    public enum FromIterator<
        Ordered: PartialOrdWitness, Items: TableItemsKind, Glue: DropGlue
    >: FromIteratorWitness
    where Ordered.Value == Held, Ordered.Other == Held, Glue.Value == Held {
        public typealias Value = BinaryHeap<Held>
        public typealias Item = Held

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(
            _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> BinaryHeap<Held> where Witness0.Value == Iterable, Witness0.Item == Held {
            try BinaryHeap.from(
                try madeIterator(iterable, witness0), Ordered.self, VecGrowth(Items.self), Glue.drop)
        }
    }
}

extension BTreeSet {
    /// `FromIterator<T>` of a set of a tree: the items sorted by the layout `Layout` is.
    public enum FromIterator<Ordered: OrdWitness, Comparing: PartialEqWitness, Layout: SortLayoutKind>:
        FromIteratorWitness
    where Ordered.Value == Held, Comparing.Value == Held, Comparing.Other == Held {
        public typealias Value = BTreeSet<Held>
        public typealias Item = Held

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> BTreeSet<Held> where Witness0.Value == Iterable, Witness0.Item == Held
        {
            try BTreeSet<Held>.gathered(try madeIterator(iterable, witness0), Ordered.self, Comparing.self, Layout.layout)
        }
    }
}

extension BTreeMap {
    /// `FromIterator<(K, V)>` of a map of a tree: the pairs sorted by the layout `Layout` is.
    public enum FromIterator<Ordered: OrdWitness, Comparing: PartialEqWitness, Layout: SortLayoutKind>:
        FromIteratorWitness
    where Ordered.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey {
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Item = (MapKey, Payload)

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> BTreeMap<MapKey, Payload> where Witness0.Value == Iterable, Witness0.Item == (MapKey, Payload)
        {
            try BTreeMap<MapKey, Payload>.gathered(
                try madeIterator(iterable, witness0), Ordered.self, Comparing.self, Layout.layout)
        }
    }
}

extension HashSet {
    /// `FromIterator<T>` of a hash set: one of the state `Making` makes, made before the iterable
    /// is made an iterator, as `with_hasher` then `extend` make it.
    public enum FromIterator<
        Hashing: HashWitness, Comparing: PartialEqWitness, Making: DefaultWitness,
        Building: BuildHasherWitness, StateGlue: DropGlue, Group: TableGroupKind,
        Items: TableItemsKind
    >: FromIteratorWitness
    where
        Hashing.Value == Held, Comparing.Value == Held, Comparing.Other == Held, Making.Value == Hasher,
        Building.Value == Hasher, StateGlue.Value == Hasher
    {
        public typealias Value = HashSet<Held, Hasher>
        public typealias Item = Held

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> HashSet<Held, Hasher> where Witness0.Value == Iterable, Witness0.Item == Held
        {
            let state = try Making.default()
            let items: Iter<Held>
            do {
                items = try madeIterator(iterable, witness0)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try StateGlue.drop(state) }
                throw panic
            }
            return try HashSet<Held, Hasher>.gathered(
                items, { () throws(Panic) -> Hasher in state }, Hashing.self, Comparing.self, Building.self,
                Items.itemSize, Group.group, .none, StateGlue.drop)
        }
    }
}

extension HashMap {
    /// `FromIterator<(K, V)>` of a hash map, made as a hash set's is.
    public enum FromIterator<
        Hashing: HashWitness, Comparing: PartialEqWitness, Making: DefaultWitness,
        Building: BuildHasherWitness, StateGlue: DropGlue, Group: TableGroupKind,
        Items: TableItemsKind
    >: FromIteratorWitness
    where
        Hashing.Value == MapKey, Comparing.Value == MapKey, Comparing.Other == MapKey, Making.Value == Hasher,
        Building.Value == Hasher, StateGlue.Value == Hasher
    {
        public typealias Value = HashMap<MapKey, Payload, Hasher>
        public typealias Item = (MapKey, Payload)

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> HashMap<MapKey, Payload, Hasher> where Witness0.Value == Iterable, Witness0.Item == (MapKey, Payload)
        {
            let state = try Making.default()
            let items: Iter<(MapKey, Payload)>
            do {
                items = try madeIterator(iterable, witness0)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try StateGlue.drop(state) }
                throw panic
            }
            return try HashMap<MapKey, Payload, Hasher>.gathered(
                items, { () throws(Panic) -> Hasher in state }, Hashing.self, Comparing.self, Building.self,
                Items.itemSize, Group.group, .none, StateGlue.drop)
        }
    }
}

extension Option {
    /// `FromIterator<Option<A>>` of `Option<V>`, where `Inner` is `V`'s `FromIterator<A>`: what
    /// `Inner` builds of the payloads, until one is a `None`, when `Glue` drops what it built.
    public enum FromIterator<Inner: FromIteratorWitness, Glue: DropGlue>: FromIteratorWitness
    where Inner.Value == Subject, Glue.Value == Subject {
        public typealias Value = Subject?
        public typealias Item = Inner.Item?

        public static func fromIter<Given, Witness0: IntoIteratorWitness>(_ iterable: Given, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Subject? where Witness0.Value == Given, Witness0.Item == Inner.Item?
        {
            try madeIterator(iterable, witness0).collectOption({ (payloads: Iter<Inner.Item>) throws(Panic) -> Subject in
                try Inner.fromIter(payloads, Iterable<Iterating<Inner.Item>>.self, at: StdLocations.current.iterators.collectFromIter)
            }, { (made: Subject) throws(Panic) in try Glue.drop(made) })
        }
    }
}

extension RustResult {
    /// `FromIterator<Result<A, E>>` of `Result<V, E>`: what `Inner` builds of what is `Ok`, until
    /// one is an `Err`, when `Glue` drops what it built.
    public enum FromIterator<Inner: FromIteratorWitness, Glue: DropGlue>: FromIteratorWitness
    where Inner.Value == Element, Glue.Value == Element {
        public typealias Value = RustResult<Element, FailureType>
        public typealias Item = RustResult<Inner.Item, FailureType>

        public static func fromIter<Given, Witness0: IntoIteratorWitness>(_ iterable: Given, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustResult<Element, FailureType> where Witness0.Value == Given, Witness0.Item == RustResult<Inner.Item, FailureType>
        {
            try madeIterator(iterable, witness0).collectResult({ (payloads: Iter<Inner.Item>) throws(Panic) -> Element in
                try Inner.fromIter(payloads, Iterable<Iterating<Inner.Item>>.self, at: StdLocations.current.iterators.collectFromIter)
            }, { (made: Element) throws(Panic) in try Glue.drop(made) })
        }
    }
}
