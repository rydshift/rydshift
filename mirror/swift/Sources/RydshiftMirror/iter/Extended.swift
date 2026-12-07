// `Extend` as a witness, and the standard library's impl of it generic code is handed.

/// `Extend<A>` of `Value`, which takes in the items of an iterable of `A`s.
public protocol ExtendWitness<A> {
    associatedtype Value
    associatedtype A
    static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A
    /// `extend_one`, handed what drops the item where Rust's default leaves it to `extend`.
    static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic)
    static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic)
}

extension ExtendWitness {
    /// Extends an object-backed value passed as its mutable reference. The object changes in
    /// place; the local cell gives the protocol its uniform mutable-reference shape.
    public static func extendObject<I, Witness0: IntoIteratorWitness>(
        _ value: Value, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        var held = value
        let place = MutRef(get: { held }, set: { held = $0 })
        try extend(place, iterable, witness0, at: location)
    }

    /// Rust's default `extend_reserve`, which reserves nothing.
    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {}

    /// Rust's default `extend_one`, an `extend` of the one item. The temporary iterator owns the
    /// item until the impl takes it and drops it if the impl returns without taking it.
    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        let items = Elements([item], .sequential)
        if let dropItem { _ = items.dropping(dropItem) }
        try extend(value, items, Iterable<IteratingAs<A, Elements<A>>>.self, at: StdLocations.current.iterators.extendOneExtend)
    }
}

extension Vec {
    /// `Extend<T>` of a vector, and `Extend<&T>` of one of `Copy` elements, which Swift holds as
    /// the elements: each item pushed, as `Vec::extend` pushes them.
    public enum Extend: ExtendWitness {
        public typealias Value = Vec<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Vec<T>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            let items = try madeIterator(iterable, witness0)
            try value.value.extend(items)
        }

        public static func extendReserve(_ value: MutRef<Vec<T>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.reserve(additional)
        }
    }
}

// The standard library's impls of `Extend` of references to what a collection holds: each steps
// what it is handed through an adapter before `Inner`, the impl of `Extend` of what it holds,
// takes it, and takes one item, or reserves, as `Inner` does.

/// `cloned`, by `Cloning`.
public enum ExtendCloned<Inner: ExtendWitness, Cloning: CloneWitness>: ExtendWitness
where Cloning.Value == Inner.A {
    public typealias Value = Inner.Value
    public typealias A = Inner.A

    public static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        let items = try madeIterator(iterable, witness0).cloned(Cloning.self)
        try Inner.extend(value, items, Iterable<IteratingAs<A, ClonedIter<A>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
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
    public typealias A = Inner.A

    public static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        let items = try madeIterator(iterable, witness0).copied()
        try Inner.extend(value, items, Iterable<IteratingAs<A, CopiedIter<A>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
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
    public typealias A = Inner.A

    public static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        let items = try madeIterator(iterable, witness0).map { (pair: A) throws(Panic) -> A in pair }
        try Inner.extend(value, items, Iterable<IteratingAs<A, MapIter<A, A>>>.self, at: location)
    }

    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?, at location: Location
    ) throws(Panic) {
        try Inner.extendOne(value, item, dropItem, at: location)
    }

    public static func extendReserve(_ value: MutRef<Value>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
        try Inner.extendReserve(value, additional, at: location)
    }
}
