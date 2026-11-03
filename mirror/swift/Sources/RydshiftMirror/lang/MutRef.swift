/// `&mut T`: a place the program changes through it. It reads and writes the place by the
/// closures it was made with, which capture the variable the place is in, so the place itself
/// is what changes. Rust keeps anything else from reaching the place while it is borrowed.
public struct MutRef<T> {
    let read: () -> T
    let write: (T) -> Void

    public init(get read: @escaping () -> T, set write: @escaping (T) -> Void) {
        self.read = read
        self.write = write
    }

    /// The value in the place, which assigning to replaces.
    public var value: T {
        get { read() }
        nonmutating set { write(newValue) }
    }
}

extension MutRef {
    /// A `&mut` of an unsized place made from one of a sized place, `&mut dyn FnMut()` of
    /// `&mut F`: it reads what `read` makes of the place. Rust assigns no value to an unsized
    /// place, so nothing writes through it.
    public static func unsized<Source>(
        _ source: MutRef<Source>, _ read: @escaping (Source) -> T
    ) -> MutRef<T> {
        MutRef(get: { read(source.value) }, set: { _ in })
    }
}

/// What `&mut T` is formatted, compared and hashed by: `T`'s impls, of the value in the place.
extension MutRef {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = MutRef<T>

        public static func fmt(_ value: MutRef<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = MutRef<T>

        public static func fmt(_ value: MutRef<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T {
        public typealias Value = MutRef<T>
        public typealias Other = MutRef<Held.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.value, other.value, at: StdLocations.current.library.mutRefEqValue)
        }

        public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(value.value, other.value)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == T {
        public typealias Value = MutRef<T>
        public typealias Other = MutRef<Held.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                value.value, other.value, at: StdLocations.current.library.mutRefPartialCmpValue)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value.value, other.value, at: StdLocations.current.library.mutRefLtValue)
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value.value, other.value, at: StdLocations.current.library.mutRefLeValue)
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value.value, other.value, at: StdLocations.current.library.mutRefGtValue)
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value.value, other.value, at: StdLocations.current.library.mutRefGeValue)
        }

        public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingLess(value.value, other.value)
        }

        public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingGreater(value.value, other.value)
        }
    }

    /// `Ord`: its value's `cmp`, and Rust's `max`, `min` and `clamp` by the reference's
    /// comparisons, which are its value's.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == T {
        public typealias Value = MutRef<T>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(value.value, other.value)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = MutRef<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: MutRef<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.value, state, hashing)
        }
    }
}
