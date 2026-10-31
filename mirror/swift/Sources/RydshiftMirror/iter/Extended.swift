// `Extend` as a witness, and the standard library's impl of it generic code is handed.

/// `Extend<A>` of `Value`, which takes in the items of an iterable of `A`s.
public protocol ExtendWitness {
    associatedtype Value
    associatedtype A
    static func extend<I, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Value>, _ iterable: I, _ witness0: Witness0.Type
    ) throws(Panic) where Witness0.Value == I, Witness0.Item == A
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
