/// `mem::Discriminant<T>`: which variant of an enum a value is, as its discriminant, of the
/// integer type `D` the enum's discriminants are of.
public struct Discriminant<D: FixedWidthInteger>: Equatable {
    let value: D

    /// `mem::discriminant`, of the discriminant of the value it is asked of.
    public init(_ value: D) {
        self.value = value
    }

    public typealias Clone = Copied<Discriminant<D>>
    public typealias Copy = Copied<Discriminant<D>>
    public typealias PartialEq = Primitive<Discriminant<D>>

    /// The discriminant's hash.
    public enum Hash: HashWitness {
        public typealias Value = Discriminant<D>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Discriminant<D>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Integer<D>.Hash.hash(value.value, state, hashing)
        }
    }

    /// A tuple struct of the discriminant.
    public enum Debug: DebugWitness {
        public typealias Value = Discriminant<D>

        public static func fmt(_ value: Discriminant<D>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("Discriminant"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Integer<D>.Debug.fmt(value.value, inner) }])
        }
    }
}
