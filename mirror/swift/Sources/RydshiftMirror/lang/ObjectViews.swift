// What a trait object of a trait of the program's is to a bound by one of its supertraits of the
// standard library's: the runtime's object of that supertrait, which the object's namespace makes
// of it, by the impl that object has of the supertrait. Each `Viewed` witness hands every call to
// that impl, so what the value's own impl writes of the supertrait is reached as its vtable
// reaches it.

/// How a trait object of the program's gives the runtime's object of one of its supertraits of
/// the standard library's, over the value it was made of where that value is.
public protocol ObjectView {
    associatedtype Value
    associatedtype ViewedObject
    static func view(_ object: Value) -> ViewedObject
}

extension ObjectView {
    /// The `&mut` of the supertrait's object of the value `object` refers to, which writes
    /// through to where that value is.
    static func lent(_ object: MutRef<Value>) -> MutRef<ViewedObject> {
        let target = view(object.value)
        return MutRef(get: { target }, set: { _ in })
    }
}

public enum ViewedOctal<View: ObjectView, Inner: OctalWitness>: OctalWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedLowerHex<View: ObjectView, Inner: LowerHexWitness>: LowerHexWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedUpperHex<View: ObjectView, Inner: UpperHexWitness>: UpperHexWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedBinary<View: ObjectView, Inner: BinaryWitness>: BinaryWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedLowerExp<View: ObjectView, Inner: LowerExpWitness>: LowerExpWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedUpperExp<View: ObjectView, Inner: UpperExpWitness>: UpperExpWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedPointer<View: ObjectView, Inner: PointerWitness>: PointerWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Inner.fmt(View.view(value), formatter)
    }
}

public enum ViewedPartialEq<View: ObjectView, Inner: PartialEqWitness>: PartialEqWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Other = Inner.Other

    public static var isEq: Swift.Bool { Inner.isEq }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Inner.eq(View.view(value), other, at: location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try Inner.ne(View.view(value), other)
    }
}

public enum ViewedAsRef<View: ObjectView, Inner: AsRefWitness>: AsRefWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Target = Inner.Target

    public static func asRef(_ value: Value) throws(Panic) -> Target {
        try Inner.asRef(View.view(value))
    }
}

public enum ViewedBorrow<View: ObjectView, Inner: BorrowWitness>: BorrowWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Borrowed = Inner.Borrowed

    public static func borrow(_ value: Value) throws(Panic) -> Borrowed {
        try Inner.borrow(View.view(value))
    }
}

public enum ViewedAsMut<View: ObjectView, Inner: AsMutWitness>: AsMutWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Lent = Inner.Lent

    public static func asMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try Inner.asMut(View.lent(value))
    }
}

public enum ViewedBorrowMut<View: ObjectView, Inner: BorrowMutWitness>: BorrowMutWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Lent = Inner.Lent
    public typealias Bound0 = ViewedBorrow<View, Inner.Bound0>

    public static func borrowMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try Inner.borrowMut(View.lent(value))
    }
}

public enum ViewedDeref<View: ObjectView, Inner: DerefWitness>: DerefWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Target = Inner.Target

    public static func deref(_ value: Value) throws(Panic) -> Target {
        try Inner.deref(View.view(value))
    }
}

public enum ViewedDerefMut<View: ObjectView, Inner: DerefMutWitness>: DerefMutWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Lent = Inner.Lent
    public typealias Bound0 = ViewedDeref<View, Inner.Bound0>

    public static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try Inner.derefMut(View.lent(value))
    }
}

public enum ViewedToString<View: ObjectView, Inner: ToStringWitness>: ToStringWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value

    public static func toString(_ value: Value) throws(Panic) -> RustString {
        try Inner.toString(View.view(value))
    }
}

public enum ViewedPartialOrd<View: ObjectView, Inner: PartialOrdWitness>: PartialOrdWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Other = Inner.Other

    public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
        try Inner.partialCmp(View.view(value), other, at: location)
    }

    public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Inner.lt(View.view(value), other, at: location)
    }

    public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Inner.le(View.view(value), other, at: location)
    }

    public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Inner.gt(View.view(value), other, at: location)
    }

    public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Inner.ge(View.view(value), other, at: location)
    }

    public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try Inner.chainingLess(View.view(value), other)
    }

    public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try Inner.chainingGreater(View.view(value), other)
    }
}
