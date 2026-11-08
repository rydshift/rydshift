// `Extend` as a witness, and the standard library's impl of it generic code is handed.

/// `Extend<A>` of `Value`, which takes in the items of an iterable of `A`s.
public protocol ExtendWitness {
    associatedtype Value
    associatedtype A
    static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A
}

extension ExtendWitness {
    /// Extends an object-backed value passed as its mutable reference. The object changes in
    /// place; the local cell gives the protocol its uniform mutable-reference shape.
    public static func extendObject<I, Witness0: IntoIteratorWitness>(
        _ value: Value, _ iterable: I, _ witness0: Witness0.Type
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A {
        var held = value
        let place = MutRef(get: { held }, set: { held = $0 })
        try extend(place, iterable, witness0)
    }

    /// Extends by one item through the impl's generic method. The temporary iterator owns the
    /// item until the impl takes it and drops it if the impl returns without taking it.
    public static func extendOne(
        _ value: MutRef<Value>, _ item: A, _ dropItem: ((A) throws(Panic) -> Void)?
    ) throws(Panic) {
        let items = Elements([item], .sequential)
        if let dropItem { _ = items.dropping(dropItem) }
        try extend(value, items, Iterable<IteratingAs<A, Elements<A>>>.self)
    }
}

extension Vec {
    /// `Extend<T>` of a vector, and `Extend<&T>` of one of `Copy` elements, which Swift holds as
    /// the elements: each item pushed, as `Vec::extend` pushes them.
    public enum Extend: ExtendWitness {
        public typealias Value = Vec<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Vec<T>>, _ iterable: I, _ witness0: Witness0.Type
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            let items = try madeIterator(iterable, witness0)
            try value.value.extend(items)
        }
    }
}
