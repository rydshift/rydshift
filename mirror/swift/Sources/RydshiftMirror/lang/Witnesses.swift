// The traits of the standard library as witnesses: each impl is a type with no values, whose
// static functions are the impl's methods for values of its `Value`. Generic code is handed the
// witness of each bound as a type, which Swift dispatches to statically.

/// `fmt::Debug`.
public protocol DebugWitness {
    associatedtype Value
    static var isTrustedRandomAccess: Swift.Bool { get }
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

extension DebugWitness {
    public static var isTrustedRandomAccess: Swift.Bool { false }
}

/// A debug witness accompanied by Rust's trusted random-access iterator marker.
public enum TrustedDebug<Held: DebugWitness>: DebugWitness {
    public typealias Value = Held.Value
    public static var isTrustedRandomAccess: Swift.Bool { true }

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Held.fmt(value, formatter)
    }
}

/// `fmt::Display`.
public protocol DisplayWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
    /// `ToString::to_string`, which the standard library specializes for some types at the
    /// type the value is, so the witness of each of those writes its own.
    static func _toString(_ value: Value) throws(Panic) -> RustString
}

extension DisplayWitness {
    public static func _toString(_ value: Value) throws(Panic) -> RustString {
        try unspecializedToString(value, Self.self)
    }
}

/// `to_string` where nothing specializes it: a string made empty, written by the `Display`.
func unspecializedToString<Shown: DisplayWitness>(_ value: Shown.Value, _ shown: Shown.Type)
    throws(Panic) -> RustString
{
    let output = RustString()
    if case .err = try Shown.fmt(value, Formatter(output)) {
        try Panics.raise(
            "a Display implementation returned an error unexpectedly: Error",
            at: StdLocations.current.text.stringDisplay)
    }
    return output
}

/// The `Display` of a type the standard library's `to_string` does not specialize for, whose
/// witness is that of one it does: a reference, a `NonZero`, a `Wrapping`, a `Saturating`.
public enum Unspecialized<Shown: DisplayWitness>: DisplayWitness {
    public typealias Value = Shown.Value

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Shown.fmt(value, formatter)
    }
}

/// `fmt::Octal`.
public protocol OctalWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::LowerHex`.
public protocol LowerHexWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::UpperHex`.
public protocol UpperHexWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::Binary`.
public protocol BinaryWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::LowerExp`.
public protocol LowerExpWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::UpperExp`.
public protocol UpperExpWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `fmt::Pointer`.
public protocol PointerWitness {
    associatedtype Value
    static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult
}

/// `Clone`.
public protocol CloneWitness {
    associatedtype Value
    static func clone(_ value: Value, at location: Location) throws(Panic) -> Value
    static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic)
    static func cloneFrom(_ value: MutRef<Value>, _ source: Value, at location: Location) throws(Panic)
}

extension CloneWitness {
    /// `Clone::clone_from`'s default replaces the target with a clone of the source, made on the
    /// library's line.
    public static func cloneFrom(
        _ value: inout Value,
        _ source: Value,
        at location: Location
    ) throws(Panic) {
        value = try clone(source, at: StdLocations.current.library.cloneFromClone)
    }

    /// Calls an overridden `clone_from` through a Rust mutable reference, writing back even when
    /// the override panics after changing the target.
    public static func cloneFrom(
        _ value: MutRef<Value>,
        _ source: Value,
        at location: Location
    ) throws(Panic) {
        var held = value.value
        defer { value.value = held }
        try cloneFrom(&held, source, at: location)
    }
}

/// `PartialEq<Other>` of `Value`.
public protocol PartialEqWitness {
    associatedtype Value
    associatedtype Other
    static var isEq: Swift.Bool { get }
    static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool
    static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool
    /// `Eq::assert_receiver_is_total_eq` of a type that is `Eq`, which a `PartialEq` witness
    /// carries: Rust's does nothing, but where the type's impl of `Eq` writes its own.
    static func assertReceiverIsTotalEq(_ value: Value) throws(Panic)
}

extension PartialEqWitness {
    public static var isEq: Swift.Bool { false }

    public static func assertReceiverIsTotalEq(_ value: Value) throws(Panic) {}

    /// `PartialEq::ne`, which is `!eq` unless an impl writes its own.
    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        !(try eq(value, other, at: StdLocations.current.library.partialEqNeEq))
    }
}

/// The `PartialEq` a `PartialOrd` impl's types have: equal where `partialCmp` gives `Equal`, as
/// Rust requires of the two.
public enum PartialEqByComparing<Comparing: PartialOrdWitness>: PartialEqWitness {
    public typealias Value = Comparing.Value
    public typealias Other = Comparing.Other

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Comparing.partialCmp(value, other, at: location) == .Equal
    }
}

/// A `PartialEq` witness accompanied by Rust's marker-trait fact that the same type is `Eq`.
public enum EqPartialEq<Held: PartialEqWitness>: PartialEqWitness {
    public typealias Value = Held.Value
    public typealias Other = Held.Other
    public static var isEq: Swift.Bool { true }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Held.eq(value, other, at: location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try Held.ne(value, other)
    }

    public static func assertReceiverIsTotalEq(_ value: Value) throws(Panic) {
        try Held.assertReceiverIsTotalEq(value)
    }
}

/// An impl of `Eq` of the program's that writes its own `assert_receiver_is_total_eq`.
public protocol EqWitness {
    associatedtype Value
    static func assertReceiverIsTotalEq(_ value: Value) throws(Panic)
}

/// A `PartialEq` witness of a type whose impl of `Eq`, `Asserting`, writes its own
/// `assert_receiver_is_total_eq`.
public enum AssertedPartialEq<Held: PartialEqWitness, Asserting: EqWitness>: PartialEqWitness
where Asserting.Value == Held.Value {
    public typealias Value = Held.Value
    public typealias Other = Held.Other
    public static var isEq: Swift.Bool { true }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try Held.eq(value, other, at: location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try Held.ne(value, other)
    }

    public static func assertReceiverIsTotalEq(_ value: Value) throws(Panic) {
        try Asserting.assertReceiverIsTotalEq(value)
    }
}

/// What a value of `T` is, cloned by Swift's own copy: a primitive, which holds nothing that
/// is shared, or a `Copy` type a protocol of Swift's bounds.
public enum Copied<Element>: CloneWitness {
    public typealias Value = Element

    @inlinable
    public static func clone(_ value: Element, at location: Location) throws(Panic) -> Element {
        value
    }
}

/// `PartialEq` of a primitive, which `==` compares.
public enum Primitive<Element: Equatable>: PartialEqWitness {
    public typealias Value = Element
    public typealias Other = Element

    @inlinable
    public static func eq(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Swift.Bool {
        value == other
    }
}

/// `Copy`: a value Swift copies, but for a closure a copy makes again from copies of what it holds,
/// which a Swift closure would share.
public protocol CopyWitness {
    associatedtype Value
    static func copy(_ value: Value) -> Value
}

extension CopyWitness {
    /// A value that holds no closure a copy makes again is copied as Swift copies it.
    @inlinable
    public static func copy(_ value: Value) -> Value { value }
}

extension Copied: CopyWitness {}

/// `Default`.
public protocol DefaultWitness {
    associatedtype Value
    static func `default`() throws(Panic) -> Value
}

/// `PartialOrd<Other>` of `Value`. Each comparison is a method of the impl's own where it
/// writes one, and otherwise what Rust's default makes of `partial_cmp`.
public protocol PartialOrdWitness {
    associatedtype Value
    associatedtype Other
    /// The impl of `PartialEq` Rust's `PartialOrd` refines, of the same types: by default the
    /// equality `partialCmp` gives, which Rust requires the two to agree on, unless an impl names
    /// its type's own.
    associatedtype Equating: PartialEqWitness = PartialEqByComparing<Self>
        where Equating.Value == Value, Equating.Other == Other
    static func partialCmp(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Ordering?
    static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool
    static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool
    static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool
    static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool
    /// `PartialOrd::__chaining_less`, which a tuple compares each field but its last by: nil
    /// where the two are equal, and otherwise whether `value` is less.
    static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool?
    /// `PartialOrd::__chaining_greater`: the same for greater.
    static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool?
}

extension PartialOrdWitness {
    public static func lt(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try partialCmp(value, other, at: StdLocations.current.library.partialOrdLtPartialCmp) == .Less
    }

    public static func le(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        let ordering = try partialCmp(value, other, at: StdLocations.current.library.partialOrdLePartialCmp)
        return ordering == .Less || ordering == .Equal
    }

    public static func gt(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        try partialCmp(value, other, at: StdLocations.current.library.partialOrdGtPartialCmp) == .Greater
    }

    public static func ge(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Swift.Bool {
        let ordering = try partialCmp(value, other, at: StdLocations.current.library.partialOrdGePartialCmp)
        return ordering == .Greater || ordering == .Equal
    }

    /// Rust's default: one `partial_cmp`, unordered being neither less nor greater.
    public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        let ordering = try partialCmp(value, other, at: StdLocations.current.library.partialOrdChainingLessPartialCmp)
        return ordering == .Equal ? nil : ordering == .Less
    }

    public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        let ordering = try partialCmp(value, other, at: StdLocations.current.library.partialOrdChainingGreaterPartialCmp)
        return ordering == .Equal ? nil : ordering == .Greater
    }

}

/// `Ord` of `Value`, whose `max`, `min` and `clamp` are the impl's own where it writes them,
/// and otherwise Rust's defaults, which compare by the `PartialOrd` it is bound by
/// (`Comparing`). Generic code of values with glue asks the `dropping` forms, handed that glue:
/// an impl's own drops what it does not give back itself (`cmp/Choose.swift`).
public protocol OrdWitness {
    associatedtype Value
    associatedtype Comparing: PartialOrdWitness where Comparing.Value == Value, Comparing.Other == Value
    static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering
    static func max(_ value: Value, _ other: Value) throws(Panic) -> Value
    static func min(_ value: Value, _ other: Value) throws(Panic) -> Value
    static func clamp(
        _ value: Value, _ low: Value, _ high: Value, at location: Location
    ) throws(Panic) -> Value
    static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value
    static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value
    static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type,
        at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value
}

extension OrdWitness {
    public static func clamp(
        _ value: Value, _ low: Value, _ high: Value, at location: Location
    ) throws(Panic) -> Value {
        if !(try Comparing.le(low, high, at: StdLocations.current.library.ordClampBounds)) {
            try Panics.raise(
                "assertion failed: min <= max", at: StdLocations.current.library.ordClampDefault)
        }
        if try Comparing.lt(value, low, at: StdLocations.current.library.ordClampBelow) { return low }
        if try Comparing.gt(value, high, at: StdLocations.current.library.ordClampAbove) { return high }
        return value
    }

    /// `if other < self { self } else { other }`: the second where the two are equal.
    public static func max(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try Comparing.lt(other, value, at: StdLocations.current.library.ordMaxCompare) ? value : other
    }

    /// `if other < self { other } else { self }`: the first where the two are equal.
    public static func min(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try Comparing.lt(other, value, at: StdLocations.current.library.ordMinCompare) ? other : value
    }

}

/// `PartialOrd` and `Ord` of what Swift orders as Rust does: an integer, a `bool`, a `char`.
public enum Ordered<Element: Comparable>: PartialOrdWitness, OrdWitness {
    public typealias Value = Element
    public typealias Other = Element
    public typealias Comparing = Ordered<Element>

    @inlinable
    public static func partialCmp(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Ordering? {
        Ordering.of(value, other)
    }

    @inlinable
    public static func cmp(_ value: Element, _ other: Element) throws(Panic) -> Ordering {
        Ordering.of(value, other)
    }

    @inlinable
    public static func lt(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Swift.Bool { value < other }

    @inlinable
    public static func le(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Swift.Bool { value <= other }

    @inlinable
    public static func gt(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Swift.Bool { value > other }

    @inlinable
    public static func ge(_ value: Element, _ other: Element, at location: Location) throws(Panic) -> Swift.Bool { value >= other }

    /// A primitive's own: equal, or else `<`.
    @inlinable
    public static func chainingLess(_ value: Element, _ other: Element) throws(Panic) -> Swift.Bool? {
        value == other ? nil : value < other
    }

    @inlinable
    public static func chainingGreater(_ value: Element, _ other: Element) throws(Panic) -> Swift.Bool? {
        value == other ? nil : value > other
    }
}
