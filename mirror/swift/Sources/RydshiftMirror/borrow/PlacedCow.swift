// A `Cow` in a program that reads the addresses of what it borrows: its borrow keeps where that lies,
// as the `MutRef` or the `MutSlice` of it, where the impls of what it borrows take the value.

/// A borrow that keeps where what it borrows, `Plain`, lies.
public protocol HeldBorrow {
    associatedtype Plain
    var lentPlain: MutRef<Plain> { get }
    static func keeping(_ lent: MutRef<Plain>) -> Self
}

extension MutRef: HeldBorrow {
    public var lentPlain: MutRef<Element> { self }
    public static func keeping(_ lent: MutRef<Element>) -> MutRef<Element> { lent }
}

extension MutSlice: HeldBorrow {
    public var lentPlain: MutRef<ArraySlice<Subject>> { lent }
    public static func keeping(_ lent: MutRef<ArraySlice<Subject>>) -> MutSlice<Subject> { MutSlice(slice: lent) }
}

/// A borrow of a run of elements: a slice, or the window that keeps where one lies.
public protocol RowBorrow {
    associatedtype Element
    var borrowedRow: ArraySlice<Element> { get }
}

extension ArraySlice: RowBorrow {
    public var borrowedRow: ArraySlice<Element> { self }
}

extension MutSlice: RowBorrow {
    public var borrowedRow: ArraySlice<Subject> { shared }
}

extension Cow where Borrow: HeldBorrow {
    /// The same `Cow` of the value it borrows, as generic code over what a `Cow` borrows holds it.
    public var plain: Cow<Borrow.Plain, Owner> {
        switch self {
        case .Borrowed(let borrowed): .Borrowed(borrowed.lentPlain.value)
        case .Owned(let owned): .Owned(owned)
        }
    }
}

/// `From` of a `Cow` whose borrow keeps its place, by `Own`, that of one that borrows by value.
public enum FromHeldCow<Held: HeldBorrow, Own: FromWitness>: FromWitness where Own.Source: PlainCow, Own.Source.Lent == Held.Plain {
    public typealias Value = Own.Value
    public typealias Source = Cow<Held, Own.Source.Kept>

    public static func from(_ value: Source) throws(Panic) -> Value { try Own.from(.of(value.plain)) }

    public static func from(_ value: Source, at location: Location) throws(Panic) -> Value {
        try Own.from(.of(value.plain), at: location)
    }
}

/// `From` for a `Cow` whose borrow keeps its place, by `Own`, that of one that borrows by value: what
/// it borrows is of no place the conversion knows.
public enum IntoHeldCow<Held: HeldBorrow, Own: FromWitness>: FromWitness where Own.Value: PlainCow, Own.Value.Lent == Held.Plain {
    public typealias Value = Cow<Held, Own.Value.Kept>
    public typealias Source = Own.Source

    public static func from(_ value: Source) throws(Panic) -> Value { held(try Own.from(value)) }

    public static func from(_ value: Source, at location: Location) throws(Panic) -> Value {
        held(try Own.from(value, at: location))
    }

    private static func held(_ made: Own.Value) -> Value {
        made.cow.crossed({ .keeping(RawPointers.lent($0)) }, { $0 })
    }
}

/// A `Cow`, as the type a conversion names.
public protocol PlainCow {
    associatedtype Lent
    associatedtype Kept
    var cow: Cow<Lent, Kept> { get }
    static func of(_ cow: Cow<Lent, Kept>) -> Self
}

extension Cow: PlainCow {
    public var cow: Cow<Borrow, Owner> { self }
    public static func of(_ cow: Cow<Borrow, Owner>) -> Cow<Borrow, Owner> { cow }
}

/// The glue of a `Cow` whose borrow is held as `Borrow`: of what one owns, `Owned`.
public enum CowGlue<Borrow, Owned: DropGlue>: DropGlue {
    public typealias Value = Cow<Borrow, Owned.Value>

    public static func drop(_ value: Value) throws(Panic) {
        if case .Owned(let owned) = value { try Owned.drop(owned) }
    }
}

/// `ToOwned` of what `Held` borrows, `Owning`, by the borrow.
public enum HeldOwning<Held: HeldBorrow, Owning: ToOwnedWitness>: ToOwnedWitness where Owning.Value == Held.Plain {
    public typealias Value = Held
    public typealias Owned = Owning.Owned

    public static func toOwned(_ value: Held) throws(Panic) -> Owned { try Owning.toOwned(value.lentPlain.value) }

    public static func toOwned(
        _ value: Held, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) -> Owned {
        try Owning.toOwned(value.lentPlain.value, dropping)
    }

    public static func borrow(_ owned: Owned) throws(Panic) -> Held {
        .keeping(try Owning.borrowLent(RawPointers.fixed(owned)))
    }

    public static func cloneInto(
        _ value: Held, _ target: MutRef<Owned>, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) {
        try Owning.cloneInto(value.lentPlain.value, target, dropping)
    }
}

/// `Deref`, `AsRef<B>` and `Borrow<B>` of such a `Cow`, which holds what it owns where `Kind` says.
public enum PlacedCow<Held: HeldBorrow, Owning: ToOwnedWitness, Kind: LaidKind>: AsRefWitness, BorrowWitness, DerefWitness
where Owning.Value == Held.Plain, Kind.Row == Swift.UInt {
    public typealias Value = Cow<Held, Owning.Owned>
    public typealias Target = Held.Plain
    public typealias Borrowed = Held.Plain

    public static func asRef(_ value: Value) throws(Panic) -> Target { try plain(value) }
    public static func borrow(_ value: Value) throws(Panic) -> Target { try plain(value) }
    public static func deref(_ value: Value) throws(Panic) -> Target { try plain(value) }

    public static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { try lent(value) }
    public static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { try lent(value) }
    public static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { try lent(value) }

    private static func plain(_ value: Value) throws(Panic) -> Target {
        switch value {
        case .Borrowed(let borrowed): return borrowed.lentPlain.value
        case .Owned(let owned): return try Owning.borrow(owned)
        }
    }

    private static func lent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> {
        switch value.value {
        case .Borrowed(let borrowed): return borrowed.lentPlain
        case .Owned(let owned):
            return try Owning.borrowLent(RawPointers.fixed(owned, at: value.placeAddress?.at(Kind.row)))
        }
    }
}

/// The same of a `Cow` of a slice, whose elements, borrowed or owned, lie as `Kind` says.
public enum PlacedCowRow<Element, Owning: ToOwnedWitness, Kind: LaidKind>: AsRefWitness, BorrowWitness, DerefWitness
where Owning.Value == ArraySlice<Element>, Owning.Owned == Vec<Element>, Kind.Row == ElementRow {
    public typealias Value = Cow<MutSlice<Element>, Vec<Element>>
    public typealias Target = ArraySlice<Element>
    public typealias Borrowed = ArraySlice<Element>

    public static func asRef(_ value: Value) throws(Panic) -> Target { row(value).shared }
    public static func borrow(_ value: Value) throws(Panic) -> Target { row(value).shared }
    public static func deref(_ value: Value) throws(Panic) -> Target { row(value).shared }

    public static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }
    public static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }
    public static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }

    private static func row(_ value: Value) -> MutSlice<Element> {
        switch value {
        case .Borrowed(let borrowed): borrowed.laidOut(Kind.row)
        case .Owned(let owned): MutSlice(vector: owned).laidOut(Kind.row)
        }
    }
}

/// The same of a `Cow` of a slice as generic code that keeps where what its `Cow` borrows lies
/// holds it: its borrow the place of the window it was made of.
public enum PlacedCowLentRow<Element, Owning: ToOwnedWitness, Kind: LaidKind>: AsRefWitness, BorrowWitness, DerefWitness
where Owning.Value == ArraySlice<Element>, Owning.Owned == Vec<Element>, Kind.Row == ElementRow {
    public typealias Value = Cow<MutRef<ArraySlice<Element>>, Vec<Element>>
    public typealias Target = ArraySlice<Element>
    public typealias Borrowed = ArraySlice<Element>

    public static func asRef(_ value: Value) throws(Panic) -> Target { row(value).shared }
    public static func borrow(_ value: Value) throws(Panic) -> Target { row(value).shared }
    public static func deref(_ value: Value) throws(Panic) -> Target { row(value).shared }

    public static func asRefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }
    public static func borrowLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }
    public static func derefLent(_ value: MutRef<Value>) throws(Panic) -> MutRef<Target> { row(value.value).lent }

    private static func row(_ value: Value) -> MutSlice<Element> {
        switch value {
        case .Borrowed(let borrowed): MutSlice(slice: borrowed).laidOut(Kind.row)
        case .Owned(let owned): MutSlice(vector: owned).laidOut(Kind.row)
        }
    }
}
