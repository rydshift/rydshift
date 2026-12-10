// The traits that view a value of an associated type generic over parameters of its own as
// another, which generic code holds as another type than the impl's (`ErasedAssociated.swift`):
// each forwards to the impl's, a place handed as one of the impl's type and what it lends read as
// the enum's. The impl of a supertrait a witness names is the enum beside it, generic at the
// erased witness, whose impl is the one the impl's names.

/// `AsRef<Target>` of such a value.
public protocol ErasedAsRef: AsRefWitness {
    static var erased: any AsRefWitness.Type { get }
}

extension ErasedAsRef {
    public static func asRef(_ value: Value) throws(Panic) -> Target {
        try erasedAsRef(erased, value, Target.self)
    }
}

func erasedAsRef<Witness: AsRefWitness, Value, Target>(
    _ witness: Witness.Type, _ value: Value, _ target: Target.Type
) throws(Panic) -> Target {
    castOrAbort(try Witness.asRef(castOrAbort(value, Witness.Value.self, "Witness.Value")), Target.self, "Target")
}

/// `Borrow<Borrowed>` of such a value.
public protocol ErasedBorrow: BorrowWitness {
    static var erased: any BorrowWitness.Type { get }
}

extension ErasedBorrow {
    public static func borrow(_ value: Value) throws(Panic) -> Borrowed {
        try erasedBorrow(erased, value, Borrowed.self)
    }
}

func erasedBorrow<Witness: BorrowWitness, Value, Borrowed>(
    _ witness: Witness.Type, _ value: Value, _ borrowed: Borrowed.Type
) throws(Panic) -> Borrowed {
    castOrAbort(try Witness.borrow(castOrAbort(value, Witness.Value.self, "Witness.Value")), Borrowed.self, "Borrowed")
}

/// `Deref` of such a value.
public protocol ErasedDeref: DerefWitness {
    static var erased: any DerefWitness.Type { get }
}

extension ErasedDeref {
    public static func deref(_ value: Value) throws(Panic) -> Target {
        try erasedDeref(erased, value, Target.self)
    }
}

func erasedDeref<Witness: DerefWitness, Value, Target>(
    _ witness: Witness.Type, _ value: Value, _ target: Target.Type
) throws(Panic) -> Target {
    castOrAbort(try Witness.deref(castOrAbort(value, Witness.Value.self, "Witness.Value")), Target.self, "Target")
}

/// `AsMut<T>` of such a value.
public protocol ErasedAsMut: AsMutWitness {
    static var erased: any AsMutWitness.Type { get }
}

extension ErasedAsMut {
    public static func asMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try erasedAsMut(erased, value, Lent.self)
    }
}

func erasedAsMut<Witness: AsMutWitness, Value, Lent>(
    _ witness: Witness.Type, _ value: MutRef<Value>, _ lent: Lent.Type
) throws(Panic) -> Lent {
    castOrAbort(try Witness.asMut(value.recast(Witness.Value.self)), Lent.self, "Lent")
}

/// `BorrowMut<Borrowed>` of such a value, whose `Bound0` is `ErasedBorrowMutBorrow` of it.
public protocol ErasedBorrowMut: BorrowMutWitness {
    static var erased: any BorrowMutWitness.Type { get }
}

extension ErasedBorrowMut {
    public static func borrowMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try erasedBorrowMut(erased, value, Lent.self)
    }
}

func erasedBorrowMut<Witness: BorrowMutWitness, Value, Lent>(
    _ witness: Witness.Type, _ value: MutRef<Value>, _ lent: Lent.Type
) throws(Panic) -> Lent {
    castOrAbort(try Witness.borrowMut(value.recast(Witness.Value.self)), Lent.self, "Lent")
}

/// The `Borrow` of an erased `BorrowMut`'s impl, of `Borrowed`.
public enum ErasedBorrowMutBorrow<Source: ErasedBorrowMut, Borrowed>: ErasedBorrow {
    public typealias Value = Source.Value

    public static var erased: any BorrowWitness.Type { erasedBorrowOfMut(Source.erased) }
}

func erasedBorrowOfMut<Witness: BorrowMutWitness>(_ witness: Witness.Type) -> any BorrowWitness.Type {
    Witness.Bound0.self
}

/// `DerefMut` of such a value, whose `Bound0` is `ErasedDerefMutDeref` of it.
public protocol ErasedDerefMut: DerefMutWitness {
    static var erased: any DerefMutWitness.Type { get }
}

extension ErasedDerefMut {
    public static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent {
        try erasedDerefMut(erased, value, Lent.self)
    }
}

func erasedDerefMut<Witness: DerefMutWitness, Value, Lent>(
    _ witness: Witness.Type, _ value: MutRef<Value>, _ lent: Lent.Type
) throws(Panic) -> Lent {
    castOrAbort(try Witness.derefMut(value.recast(Witness.Value.self)), Lent.self, "Lent")
}

/// The `Deref` of an erased `DerefMut`'s impl, of `Target`.
public enum ErasedDerefMutDeref<Source: ErasedDerefMut, Target>: ErasedDeref {
    public typealias Value = Source.Value

    public static var erased: any DerefWitness.Type { erasedDerefOfMut(Source.erased) }
}

func erasedDerefOfMut<Witness: DerefMutWitness>(_ witness: Witness.Type) -> any DerefWitness.Type {
    Witness.Bound0.self
}

/// `Index<Idx>` of such a value.
public protocol ErasedIndex: IndexWitness {
    static var erased: any IndexWitness.Type { get }
}

extension ErasedIndex {
    public static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Output {
        try erasedIndex(erased, value, index, Output.self, location)
    }
}

func erasedIndex<Witness: IndexWitness, Value, Idx, Output>(
    _ witness: Witness.Type, _ value: Value, _ index: Idx, _ output: Output.Type,
    _ location: Location
) throws(Panic) -> Output {
    castOrAbort(try Witness.index(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(index, Witness.Idx.self, "Witness.Idx"), at: location), Output.self, "Output")
}

/// `IndexMut<Idx>` of such a value, whose `Bound0` is `ErasedIndexMutIndex` of it.
public protocol ErasedIndexMut: IndexMutWitness {
    static var erased: any IndexMutWitness.Type { get }
}

extension ErasedIndexMut {
    public static func indexMut(
        _ value: MutRef<Value>, _ index: Idx, at location: Location
    ) throws(Panic) -> Lent {
        try erasedIndexMut(erased, value, index, Lent.self, location)
    }
}

func erasedIndexMut<Witness: IndexMutWitness, Value, Idx, Lent>(
    _ witness: Witness.Type, _ value: MutRef<Value>, _ index: Idx, _ lent: Lent.Type,
    _ location: Location
) throws(Panic) -> Lent {
    castOrAbort(try Witness.indexMut(
        value.recast(Witness.Value.self), castOrAbort(index, Witness.Idx.self, "Witness.Idx"), at: location), Lent.self, "Lent")
}

/// The `Index` of an erased `IndexMut`'s impl, of `Output`.
public enum ErasedIndexMutIndex<Source: ErasedIndexMut, Output>: ErasedIndex {
    public typealias Value = Source.Value
    public typealias Idx = Source.Idx

    public static var erased: any IndexWitness.Type { erasedIndexOfMut(Source.erased) }
}

func erasedIndexOfMut<Witness: IndexMutWitness>(_ witness: Witness.Type) -> any IndexWitness.Type {
    Witness.Bound0.self
}

/// `Error` of such a value, whose `Bound0` and `Bound1` are `ErasedErrorDebug` and
/// `ErasedErrorDisplay` of it.
public protocol ErasedError: ErrorWitness {
    static var erased: any ErrorWitness.Type { get }
}

extension ErasedError {
    public static func source(_ value: Value) throws(Panic) -> DynError? {
        try erasedSource(erased, value)
    }

    public static func description(_ value: Value) throws(Panic) -> Str {
        try erasedDescription(erased, value)
    }

    public static func cause(_ value: Value) throws(Panic) -> DynError? {
        try erasedCause(erased, value)
    }
}

func erasedSource<Witness: ErrorWitness, Value>(
    _ witness: Witness.Type, _ value: Value
) throws(Panic) -> DynError? {
    try Witness.source(castOrAbort(value, Witness.Value.self, "Witness.Value"))
}

func erasedDescription<Witness: ErrorWitness, Value>(
    _ witness: Witness.Type, _ value: Value
) throws(Panic) -> Str {
    try Witness.description(castOrAbort(value, Witness.Value.self, "Witness.Value"))
}

func erasedCause<Witness: ErrorWitness, Value>(
    _ witness: Witness.Type, _ value: Value
) throws(Panic) -> DynError? {
    try Witness.cause(castOrAbort(value, Witness.Value.self, "Witness.Value"))
}

/// The `Debug` of an erased `Error`'s impl.
public enum ErasedErrorDebug<Source: ErasedError>: ErasedDebug {
    public typealias Value = Source.Value

    public static var erased: any DebugWitness.Type { erasedErrorDebug(Source.erased) }
}

func erasedErrorDebug<Witness: ErrorWitness>(_ witness: Witness.Type) -> any DebugWitness.Type {
    Witness.Bound0.self
}

/// The `Display` of an erased `Error`'s impl.
public enum ErasedErrorDisplay<Source: ErasedError>: ErasedDisplay {
    public typealias Value = Source.Value

    public static var erased: any DisplayWitness.Type { erasedErrorDisplay(Source.erased) }
}

func erasedErrorDisplay<Witness: ErrorWitness>(_ witness: Witness.Type) -> any DisplayWitness.Type {
    Witness.Bound1.self
}
