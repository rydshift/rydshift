// `FromIterator` of the collections of `std::collections`, as witnesses generic code is handed:
// each built as a call that collects into it builds it, with what it orders or hashes its items
// by, and the layout it sorts by or grows by, as types; and of an option or a result of what
// another such witness builds.

extension VecDeque {
    /// `FromIterator<T>` of a deque: a vector of the items, as a ring, which grows by the layout
    /// of its elements `Items` gives.
    public enum FromIterator<Items: TableItemsKind>: FromIteratorWitness {
        public typealias Value = VecDeque<T>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> VecDeque<T> where Witness0.Value == I, Witness0.Item == T
        {
            try VecDeque<T>.gathered(try madeIterator(iterable, witness0), VecGrowth(Items.self))
        }
    }
}

extension BinaryHeap {
    /// `FromIterator<T>` of a heap: a vector gathered from the items, then rebuilt as a heap.
    public enum FromIterator<
        Ordered: PartialOrdWitness, Items: TableItemsKind, Glue: DropGlue
    >: FromIteratorWitness
    where Ordered.Value == T, Ordered.Other == T, Glue.Value == T {
        public typealias Value = BinaryHeap<T>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(
            _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> BinaryHeap<T> where Witness0.Value == I, Witness0.Item == T {
            try BinaryHeap.from(
                try madeIterator(iterable, witness0), Ordered.self, VecGrowth(Items.self), Glue.drop)
        }
    }
}

extension BTreeSet {
    /// `FromIterator<T>` of a set of a tree: the items sorted by the layout `Layout` is.
    public enum FromIterator<Ordered: OrdWitness, Comparing: PartialEqWitness, Layout: SortLayoutKind>:
        FromIteratorWitness
    where Ordered.Value == T, Comparing.Value == T, Comparing.Other == T {
        public typealias Value = BTreeSet<T>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> BTreeSet<T> where Witness0.Value == I, Witness0.Item == T
        {
            try BTreeSet<T>.gathered(try madeIterator(iterable, witness0), Ordered.self, Comparing.self, Layout.layout)
        }
    }
}

extension BTreeMap {
    /// `FromIterator<(K, V)>` of a map of a tree: the pairs sorted by the layout `Layout` is.
    public enum FromIterator<Ordered: OrdWitness, Comparing: PartialEqWitness, Layout: SortLayoutKind>:
        FromIteratorWitness
    where Ordered.Value == K, Comparing.Value == K, Comparing.Other == K {
        public typealias Value = BTreeMap<K, V>
        public typealias A = (K, V)

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> BTreeMap<K, V> where Witness0.Value == I, Witness0.Item == (K, V)
        {
            try BTreeMap<K, V>.gathered(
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
        Hashing.Value == T, Comparing.Value == T, Comparing.Other == T, Making.Value == S,
        Building.Value == S, StateGlue.Value == S
    {
        public typealias Value = HashSet<T, S>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> HashSet<T, S> where Witness0.Value == I, Witness0.Item == T
        {
            let state = try Making.default()
            let items: Iter<T>
            do {
                items = try madeIterator(iterable, witness0)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try StateGlue.drop(state) }
                throw panic
            }
            return try HashSet<T, S>.gathered(
                items, { () throws(Panic) -> S in state }, Hashing.self, Comparing.self, Building.self,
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
        Hashing.Value == K, Comparing.Value == K, Comparing.Other == K, Making.Value == S,
        Building.Value == S, StateGlue.Value == S
    {
        public typealias Value = HashMap<K, V, S>
        public typealias A = (K, V)

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> HashMap<K, V, S> where Witness0.Value == I, Witness0.Item == (K, V)
        {
            let state = try Making.default()
            let items: Iter<(K, V)>
            do {
                items = try madeIterator(iterable, witness0)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try StateGlue.drop(state) }
                throw panic
            }
            return try HashMap<K, V, S>.gathered(
                items, { () throws(Panic) -> S in state }, Hashing.self, Comparing.self, Building.self,
                Items.itemSize, Group.group, .none, StateGlue.drop)
        }
    }
}

extension Option {
    /// `FromIterator<Option<A>>` of `Option<V>`, where `Inner` is `V`'s `FromIterator<A>`: what
    /// `Inner` builds of the payloads, until one is a `None`, when `Glue` drops what it built.
    public enum FromIterator<Inner: FromIteratorWitness, Glue: DropGlue>: FromIteratorWitness
    where Inner.Value == T, Glue.Value == T {
        public typealias Value = T?
        public typealias A = Inner.A?

        public static func fromIter<Given, Witness0: IntoIteratorWitness>(_ iterable: Given, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> T? where Witness0.Value == Given, Witness0.Item == Inner.A?
        {
            try madeIterator(iterable, witness0).collectOption({ (payloads: Iter<Inner.A>) throws(Panic) -> T in
                try Inner.fromIter(payloads, Iterable<Iterating<Inner.A>>.self, at: StdLocations.current.iterators.collectFromIter)
            }, { (made: T) throws(Panic) in try Glue.drop(made) })
        }
    }
}

extension RustResult {
    /// `FromIterator<Result<A, E>>` of `Result<V, E>`: what `Inner` builds of what is `Ok`, until
    /// one is an `Err`, when `Glue` drops what it built.
    public enum FromIterator<Inner: FromIteratorWitness, Glue: DropGlue>: FromIteratorWitness
    where Inner.Value == T, Glue.Value == T {
        public typealias Value = RustResult<T, E>
        public typealias A = RustResult<Inner.A, E>

        public static func fromIter<Given, Witness0: IntoIteratorWitness>(_ iterable: Given, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> RustResult<T, E> where Witness0.Value == Given, Witness0.Item == RustResult<Inner.A, E>
        {
            try madeIterator(iterable, witness0).collectResult({ (payloads: Iter<Inner.A>) throws(Panic) -> T in
                try Inner.fromIter(payloads, Iterable<Iterating<Inner.A>>.self, at: StdLocations.current.iterators.collectFromIter)
            }, { (made: T) throws(Panic) in try Glue.drop(made) })
        }
    }
}
