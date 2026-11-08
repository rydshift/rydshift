/// `PartialEq` of pinned pointers compares the values they dereference to.
public enum PinnedPartialEq<
    Left: DerefWitness, Right: DerefWitness, Compared: PartialEqWitness
>: PartialEqWitness
where Compared.Value == Left.Target, Compared.Other == Right.Target {
    public typealias Value = Left.Value
    public typealias Other = Right.Value

    public static func eq(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try Compared.eq(Left.deref(value), Right.deref(other), at: location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try Compared.ne(Left.deref(value), Right.deref(other))
    }
}

/// `PartialOrd` of pinned pointers forwards each method to the dereferenced values.
public enum PinnedPartialOrd<
    Left: DerefWitness, Right: DerefWitness, Compared: PartialOrdWitness
>: PartialOrdWitness
where Compared.Value == Left.Target, Compared.Other == Right.Target {
    public typealias Value = Left.Value
    public typealias Other = Right.Value

    public static func partialCmp(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Ordering? {
        try Compared.partialCmp(Left.deref(value), Right.deref(other), at: location)
    }

    public static func lt(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try Compared.lt(Left.deref(value), Right.deref(other), at: location)
    }

    public static func le(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try Compared.le(Left.deref(value), Right.deref(other), at: location)
    }

    public static func gt(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try Compared.gt(Left.deref(value), Right.deref(other), at: location)
    }

    public static func ge(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try Compared.ge(Left.deref(value), Right.deref(other), at: location)
    }
}

/// `Ord` of a pinned pointer compares the values it dereferences to.
public enum PinnedOrd<View: DerefWitness, Compared: OrdWitness>: OrdWitness
where Compared.Value == View.Target {
    public typealias Value = View.Value
    public typealias Comparing = PinnedPartialOrd<View, View, Compared.Comparing>

    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        try Compared.cmp(View.deref(value), View.deref(other))
    }
}

/// `Hash` of a pinned pointer hashes the value it dereferences to.
public enum PinnedHash<View: DerefWitness, Hashed: HashWitness>: HashWitness
where Hashed.Value == View.Target {
    public typealias Value = View.Value

    public static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try Hashed.hash(View.deref(value), state, hashing)
    }
}
