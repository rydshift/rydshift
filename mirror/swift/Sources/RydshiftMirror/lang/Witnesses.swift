// The traits of the standard library as witnesses: each impl is a type with no values, whose
// static functions are the impl's methods for values of its `Value`. Generic code is handed the
// witness of each bound as a type, which Swift dispatches to statically.

/// `fmt::Debug`.
public protocol DebugWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::Display`.
public protocol DisplayWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `Clone`.
public protocol CloneWitness {
    associatedtype Value
    static func clone(_ value: Value) throws(Panic) -> Value
}

/// `PartialEq<Other>` of `Value`.
public protocol PartialEqWitness {
    associatedtype Value
    associatedtype Other
    static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool
}

extension PartialEqWitness {
    /// `PartialEq::ne`, which is `!eq` unless an impl writes its own.
    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        !(try eq(value, other))
    }
}

/// What a value of `T` is, cloned by Swift's own copy: a primitive, which holds nothing that
/// is shared.
public enum Copied<T>: CloneWitness {
    public typealias Value = T

    @inlinable
    public static func clone(_ value: T) throws(Panic) -> T {
        value
    }
}

/// `PartialEq` of a primitive, which `==` compares.
public enum Primitive<T: Equatable>: PartialEqWitness {
    public typealias Value = T
    public typealias Other = T

    @inlinable
    public static func eq(_ value: T, _ other: T) throws(Panic) -> Swift.Bool {
        value == other
    }
}
