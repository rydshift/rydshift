// `Index` and `IndexMut` as witnesses, and a vector's by a position.

/// `Index<Idx>` of `Value`: a shared borrow of an `Output`, which Swift holds as the value.
public protocol IndexWitness {
    associatedtype Value
    associatedtype Idx
    associatedtype Output
    static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Output
}

/// `IndexMut<Idx>` of `Value`, whose `Lent` is a `&mut` of the `Output` of `Bound0`, its impl of
/// `Index`.
public protocol IndexMutWitness {
    associatedtype Value
    associatedtype Idx
    associatedtype Lent
    associatedtype Bound0: IndexWitness where Bound0.Value == Value, Bound0.Idx == Idx
    static func indexMut(
        _ value: MutRef<Value>, _ index: Idx, at location: Location
    ) throws(Panic) -> Lent
}

extension Vec {
    /// `Index<usize>` of a vector: the element at the position, which panics past its end.
    public enum IndexPosition: IndexWitness {
        public typealias Value = Vec<T>
        public typealias Idx = Swift.UInt
        public typealias Output = T

        public static func index(
            _ value: Vec<T>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> T {
            let position = try Bounds.checked(index, value.elements.count, at: location)
            return value.elements[position]
        }
    }

    /// `IndexMut<usize>` of a vector: the place of the element at the position, which panics past
    /// its end.
    public enum IndexMutPosition: IndexMutWitness {
        public typealias Value = Vec<T>
        public typealias Idx = Swift.UInt
        public typealias Lent = MutRef<T>
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<Vec<T>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> MutRef<T> {
            let vector = value.value
            let position = try Bounds.checked(index, vector.elements.count, at: location)
            return MutRef(
                get: { vector.elements[position] },
                set: { (written: T) in vector.elements[position] = written })
        }
    }
}
