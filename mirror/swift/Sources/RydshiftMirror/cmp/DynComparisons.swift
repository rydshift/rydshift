/// `dyn PartialEq<Rhs>` and `dyn PartialOrd<Rhs>`: the value each was made of, compared through
/// the concrete type's witness, whose methods it does not override are the trait's defaults for
/// that type, and the glue that drops what it owns.

public struct DynPartialEq<Rhs>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let equal: (Rhs, Location) throws(Panic) -> Swift.Bool
    let unequal: (Rhs) throws(Panic) -> Swift.Bool
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init<Comparing: PartialEqWitness>(
        _ value: Comparing.Value, _ comparing: Comparing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Comparing.Other == Rhs {
        equal = { (other: Rhs, location: Location) throws(Panic) in try Comparing.eq(value, other, at: location) }
        unequal = { (other: Rhs) throws(Panic) in try Comparing.ne(value, other) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's own `PartialEq`.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = DynPartialEq<Rhs>
        public typealias Other = Rhs

        public static func eq(_ value: DynPartialEq<Rhs>, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.equal(other, location)
        }

        public static func ne(_ value: DynPartialEq<Rhs>, _ other: Rhs) throws(Panic) -> Swift.Bool {
            try value.unequal(other)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynPartialOrd<Rhs>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let equal: (Rhs, Location) throws(Panic) -> Swift.Bool
    let unequal: (Rhs) throws(Panic) -> Swift.Bool
    let compare: (Rhs, Location) throws(Panic) -> Ordering?
    let less: (Rhs, Location) throws(Panic) -> Swift.Bool
    let lessOrEqual: (Rhs, Location) throws(Panic) -> Swift.Bool
    let greater: (Rhs, Location) throws(Panic) -> Swift.Bool
    let greaterOrEqual: (Rhs, Location) throws(Panic) -> Swift.Bool
    let chainedLess: (Rhs) throws(Panic) -> Swift.Bool?
    let chainedGreater: (Rhs) throws(Panic) -> Swift.Bool?
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    /// Made of the concrete type's `PartialOrd`, and its `PartialEq`, the supertrait it stands on.
    public init<Ordered: PartialOrdWitness, Comparing: PartialEqWitness>(
        _ value: Ordered.Value, _ ordered: Ordered.Type, _ comparing: Comparing.Type,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) where Ordered.Other == Rhs, Comparing.Value == Ordered.Value, Comparing.Other == Rhs {
        equal = { (other: Rhs, location: Location) throws(Panic) in try Comparing.eq(value, other, at: location) }
        unequal = { (other: Rhs) throws(Panic) in try Comparing.ne(value, other) }
        compare = { (other: Rhs, location: Location) throws(Panic) in try Ordered.partialCmp(value, other, at: location) }
        less = { (other: Rhs, location: Location) throws(Panic) in try Ordered.lt(value, other, at: location) }
        lessOrEqual = { (other: Rhs, location: Location) throws(Panic) in try Ordered.le(value, other, at: location) }
        greater = { (other: Rhs, location: Location) throws(Panic) in try Ordered.gt(value, other, at: location) }
        greaterOrEqual = { (other: Rhs, location: Location) throws(Panic) in try Ordered.ge(value, other, at: location) }
        chainedLess = { (other: Rhs) throws(Panic) in try Ordered.chainingLess(value, other) }
        chainedGreater = { (other: Rhs) throws(Panic) in try Ordered.chainingGreater(value, other) }
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    /// The object's `PartialEq`, its supertrait's.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = DynPartialOrd<Rhs>
        public typealias Other = Rhs

        public static func eq(_ value: DynPartialOrd<Rhs>, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.equal(other, location)
        }

        public static func ne(_ value: DynPartialOrd<Rhs>, _ other: Rhs) throws(Panic) -> Swift.Bool {
            try value.unequal(other)
        }
    }

    /// The object's own `PartialOrd`.
    public enum PartialOrd: PartialOrdWitness {
        public typealias Value = DynPartialOrd<Rhs>
        public typealias Other = Rhs

        public static func partialCmp(_ value: Value, _ other: Rhs, at location: Location) throws(Panic) -> Ordering? {
            try value.compare(other, location)
        }

        public static func lt(_ value: Value, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.less(other, location)
        }

        public static func le(_ value: Value, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.lessOrEqual(other, location)
        }

        public static func gt(_ value: Value, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.greater(other, location)
        }

        public static func ge(_ value: Value, _ other: Rhs, at location: Location) throws(Panic) -> Swift.Bool {
            try value.greaterOrEqual(other, location)
        }

        public static func chainingLess(_ value: Value, _ other: Rhs) throws(Panic) -> Swift.Bool? {
            try value.chainedLess(other)
        }

        public static func chainingGreater(_ value: Value, _ other: Rhs) throws(Panic) -> Swift.Bool? {
            try value.chainedGreater(other)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}
