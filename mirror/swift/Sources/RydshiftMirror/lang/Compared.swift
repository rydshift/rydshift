/// How code holds a reference that is compared: as the value it refers to, or as where that lies.
public protocol Referring {
    associatedtype Holding
    associatedtype Referent
    static func referent(_ held: Holding) -> Referent
}

/// A reference held as the value it refers to.
public enum HeldWhole<Referent>: Referring {
    public static func referent(_ held: Referent) -> Referent { held }
}

/// A reference held as the place its value lies in.
public enum HeldPlace<Referent>: Referring {
    public static func referent(_ held: MutRef<Referent>) -> Referent { held.value }
}

/// A reference to a slice held as where its elements lie.
public enum HeldSlice<Element>: Referring {
    public static func referent(_ held: MutSlice<Element>) -> ArraySlice<Element> { held.shared }

    /// A slice is hashed as the elements it views.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == ArraySlice<Element> {
        public typealias Value = MutSlice<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: MutSlice<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.shared, state, hashing)
        }
    }
}

/// What two references of which either is held as a place are compared by, as `Referred` says of
/// those held as what they refer to: by the impls of that, each handed the line of the standard
/// library's impl for the reference that calls it.
public enum Compared<Left: Referring, Right: Referring, Sites: ReferenceSites> {
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness
    where Held.Value == Left.Referent, Held.Other == Right.Referent {
        public typealias Value = Left.Holding
        public typealias Other = Right.Holding

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(Left.referent(value), Right.referent(other), at: Sites.eq)
        }

        public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(Left.referent(value), Right.referent(other))
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness
    where Held.Value == Left.Referent, Held.Other == Right.Referent {
        public typealias Value = Left.Holding
        public typealias Other = Right.Holding

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(Left.referent(value), Right.referent(other), at: Sites.partialCmp)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(Left.referent(value), Right.referent(other), at: Sites.lt)
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(Left.referent(value), Right.referent(other), at: Sites.le)
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(Left.referent(value), Right.referent(other), at: Sites.gt)
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(Left.referent(value), Right.referent(other), at: Sites.ge)
        }

        public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingLess(Left.referent(value), Right.referent(other))
        }

        public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingGreater(Left.referent(value), Right.referent(other))
        }
    }

    public enum Ord<Held: OrdWitness>: OrdWitness
    where Held.Value == Left.Referent, Left.Holding == Right.Holding, Left.Referent == Right.Referent {
        public typealias Value = Left.Holding
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(Left.referent(value), Left.referent(other))
        }
    }
}
