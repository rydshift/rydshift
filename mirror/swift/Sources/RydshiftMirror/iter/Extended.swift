// `Extend` as a witness, and the standard library's impl of it generic code is handed.

/// `Extend<A>` of `Value`, which takes in the items of an iterable of `A`s.
public protocol ExtendWitness<Item> {
    associatedtype Value
    associatedtype Item
    static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item
    /// `extend_one`, handed what drops the item where Rust's default leaves it to `extend`.
    static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic)
    static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic)
}

extension ExtendWitness {
    /// Extends an object-backed value passed as its mutable reference. The object changes in
    /// place; the local cell gives the protocol its uniform mutable-reference shape.
    public static func extendObject<Iterable, Witness0: IntoIteratorWitness>(
        _ value: Value, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
        var held = value
        let place = MutRef(get: { held }, set: { value in held = value })
        try extend(place, iterable, witness0, at: location)
    }

    /// Rust's default `extend_reserve`, which reserves nothing.
    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {}

    /// Rust's default `extend_one`, an `extend` of the one item. The temporary iterator owns the
    /// item until the impl takes it and drops it if the impl returns without taking it.
    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        let items = Elements([item], .sequential)
        if let dropItem { _ = items.dropping(dropItem) }
        try extend(value, items, Iterable<IteratingAs<Item, Elements<Item>>>.self, at: StdLocations.current.iterators.extendOneExtend)
    }
}

extension Vec {
    /// `Extend<T>` of a vector, and `Extend<&T>` of one of `Copy` elements, which Swift holds as
    /// the elements: each item pushed, as `Vec::extend` pushes them.
    public enum Extend: ExtendWitness {
        public typealias Value = Vec<Held>
        public typealias Item = Held

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Vec<Held>>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Held {
            let items = try madeIterator(iterable, witness0)
            try value.value.extend(items)
        }

        public static func extendReserve(_ value: MutRef<Vec<Held>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.reserve(additional)
        }
    }
}

// The standard library's impls of `Extend` of references to what a collection holds: each steps
// what it is handed through an adapter before `Inner`, the impl of `Extend` of what it holds,
// takes it, and takes one item, or reserves, as `Inner` does.

/// `cloned`, by `Cloning`.
public enum ExtendCloned<Inner: ExtendWitness, Cloning: CloneWitness>: ExtendWitness
where Cloning.Value == Inner.Item {
    public typealias Value = Inner.Value
    public typealias Item = Inner.Item

    public static func extend<Iterator, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterator, Witness0.Item == Item {
        let items = try madeIterator(iterable, witness0).cloned(Cloning.self)
        try Inner.extend(value, items, Iterable<IteratingAs<Item, ClonedIter<Item>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Inner.extendOne(value, item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Inner.extendReserve(value, additional, at: location)
    }
}

/// `copied`.
public enum ExtendCopied<Inner: ExtendWitness>: ExtendWitness {
    public typealias Value = Inner.Value
    public typealias Item = Inner.Item

    public static func extend<Iterator, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterator, Witness0.Item == Item {
        let items = try madeIterator(iterable, witness0).copied()
        try Inner.extend(value, items, Iterable<IteratingAs<Item, CopiedIter<Item>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Inner.extendOne(value, item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Inner.extendReserve(value, additional, at: location)
    }
}

/// A `map` of each pair of references to the pair it copies.
public enum ExtendMapped<Inner: ExtendWitness>: ExtendWitness {
    public typealias Value = Inner.Value
    public typealias Item = Inner.Item

    public static func extend<Iterator, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterator, Witness0.Item == Item {
        let items = try madeIterator(iterable, witness0).map { (pair: Item) throws(Panic) -> Item in pair }
        try Inner.extend(value, items, Iterable<IteratingAs<Item, MapIter<Item, Item>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: Item, _ dropItem: ((Item) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Inner.extendOne(value, item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Inner.extendReserve(value, additional, at: location)
    }
}
