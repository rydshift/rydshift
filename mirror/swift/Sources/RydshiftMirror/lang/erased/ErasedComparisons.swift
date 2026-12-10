// The comparison, hashing, defaulting and copying traits of a value of an associated type generic
// over parameters of its own, which generic code holds as another type than the impl's
// (`ErasedAssociated.swift`): each forwards every requirement to the impl's, which writes its own
// or takes Rust's default.

/// `PartialEq<Other>` of such a value.
public protocol ErasedPartialEq: PartialEqWitness {
    static var erased: any PartialEqWitness.Type { get }
}

extension ErasedPartialEq {
    public static var isEq: Swift.Bool { erased.isEq }

    public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try erasedEq(erased, value, other, location)
    }

    public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
        try erasedNe(erased, value, other)
    }
}

func erasedEq<Witness: PartialEqWitness, Value, Other>(
    _ witness: Witness.Type, _ value: Value, _ other: Other, _ location: Location
) throws(Panic) -> Swift.Bool {
    try Witness.eq(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(other, Witness.Other.self, "Witness.Other"), at: location)
}

func erasedNe<Witness: PartialEqWitness, Value, Other>(
    _ witness: Witness.Type, _ value: Value, _ other: Other
) throws(Panic) -> Swift.Bool {
    try Witness.ne(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(other, Witness.Other.self, "Witness.Other"))
}

/// One comparison of `PartialOrd`, which an erased witness forwards to the impl's.
enum Comparison {
    case lt, le, gt, ge
}

/// `PartialOrd<Other>` of such a value.
public protocol ErasedPartialOrd: PartialOrdWitness {
    static var erased: any PartialOrdWitness.Type { get }
}

extension ErasedPartialOrd {
    public static func partialCmp(
        _ value: Value, _ other: Other, at location: Location
    ) throws(Panic) -> Ordering? {
        try erasedPartialCmp(erased, value, other, location)
    }

    public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try erasedCompared(erased, .lt, value, other, location)
    }

    public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try erasedCompared(erased, .le, value, other, location)
    }

    public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try erasedCompared(erased, .gt, value, other, location)
    }

    public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
        try erasedCompared(erased, .ge, value, other, location)
    }

    public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try erasedChaining(erased, less: true, value, other)
    }

    public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
        try erasedChaining(erased, less: false, value, other)
    }
}

func erasedPartialCmp<Witness: PartialOrdWitness, Value, Other>(
    _ witness: Witness.Type, _ value: Value, _ other: Other, _ location: Location
) throws(Panic) -> Ordering? {
    try Witness.partialCmp(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(other, Witness.Other.self, "Witness.Other"), at: location)
}

func erasedCompared<Witness: PartialOrdWitness, Value, Other>(
    _ witness: Witness.Type, _ comparison: Comparison, _ value: Value, _ other: Other,
    _ location: Location
) throws(Panic) -> Swift.Bool {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    let compared = castOrAbort(other, Witness.Other.self, "Witness.Other")
    switch comparison {
    case .lt: return try Witness.lt(held, compared, at: location)
    case .le: return try Witness.le(held, compared, at: location)
    case .gt: return try Witness.gt(held, compared, at: location)
    case .ge: return try Witness.ge(held, compared, at: location)
    }
}

func erasedChaining<Witness: PartialOrdWitness, Value, Other>(
    _ witness: Witness.Type, less: Swift.Bool, _ value: Value, _ other: Other
) throws(Panic) -> Swift.Bool? {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    let compared = castOrAbort(other, Witness.Other.self, "Witness.Other")
    return less
        ? try Witness.chainingLess(held, compared)
        : try Witness.chainingGreater(held, compared)
}

/// `Ord` of such a value, whose `Comparing` is `ErasedOrdComparing` of it.
public protocol ErasedOrd: OrdWitness {
    static var erased: any OrdWitness.Type { get }
}

extension ErasedOrd {
    public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
        try erasedCmp(erased, value, other)
    }

    public static func max(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try erasedChosen(erased, .max, value, other)
    }

    public static func min(_ value: Value, _ other: Value) throws(Panic) -> Value {
        try erasedChosen(erased, .min, value, other)
    }

    public static func clamp(
        _ value: Value, _ low: Value, _ high: Value, at location: Location
    ) throws(Panic) -> Value {
        try erasedClamp(erased, value, low, high, location)
    }

    public static func maxDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try erasedChosenDropping(erased, .max, value, other, dropValue)
    }

    public static func minDropping<Glue: DropGlue>(
        _ value: Value, _ other: Value, _ dropValue: Glue.Type
    ) throws(Panic) -> Value where Glue.Value == Value {
        try erasedChosenDropping(erased, .min, value, other, dropValue)
    }

    public static func clampDropping<Glue: DropGlue>(
        _ value: Value, _ low: Value, _ high: Value, _ dropValue: Glue.Type,
        at location: Location
    ) throws(Panic) -> Value where Glue.Value == Value {
        try erasedClampDropping(erased, value, low, high, dropValue, location)
    }
}

/// Which of two values `Ord` chooses.
enum Chosen {
    case max, min
}

func erasedCmp<Witness: OrdWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ other: Value
) throws(Panic) -> Ordering {
    try Witness.cmp(castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(other, Witness.Value.self, "Witness.Value"))
}

func erasedChosen<Witness: OrdWitness, Value>(
    _ witness: Witness.Type, _ chosen: Chosen, _ value: Value, _ other: Value
) throws(Panic) -> Value {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    let compared = castOrAbort(other, Witness.Value.self, "Witness.Value")
    switch chosen {
    case .max: return castOrAbort(try Witness.max(held, compared), Value.self, "Value")
    case .min: return castOrAbort(try Witness.min(held, compared), Value.self, "Value")
    }
}

func erasedClamp<Witness: OrdWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ low: Value, _ high: Value, _ location: Location
) throws(Panic) -> Value {
    castOrAbort(try Witness.clamp(
        castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(low, Witness.Value.self, "Witness.Value"), castOrAbort(high, Witness.Value.self, "Witness.Value"), at: location), Value.self, "Value")
}

func erasedChosenDropping<Witness: OrdWitness, Glue: DropGlue>(
    _ witness: Witness.Type, _ chosen: Chosen, _ value: Glue.Value, _ other: Glue.Value,
    _ dropValue: Glue.Type
) throws(Panic) -> Glue.Value {
    let held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    let compared = castOrAbort(other, Witness.Value.self, "Witness.Value")
    let dropping = RecastGlue<Glue, Witness.Value>.self
    switch chosen {
    case .max: return castOrAbort(try Witness.maxDropping(held, compared, dropping), Glue.Value.self, "Glue.Value")
    case .min: return castOrAbort(try Witness.minDropping(held, compared, dropping), Glue.Value.self, "Glue.Value")
    }
}

func erasedClampDropping<Witness: OrdWitness, Glue: DropGlue>(
    _ witness: Witness.Type, _ value: Glue.Value, _ low: Glue.Value, _ high: Glue.Value,
    _ dropValue: Glue.Type, _ location: Location
) throws(Panic) -> Glue.Value {
    castOrAbort(try Witness.clampDropping(
        castOrAbort(value, Witness.Value.self, "Witness.Value"), castOrAbort(low, Witness.Value.self, "Witness.Value"), castOrAbort(high, Witness.Value.self, "Witness.Value"),
        RecastGlue<Glue, Witness.Value>.self, at: location), Glue.Value.self, "Glue.Value")
}

/// The `PartialOrd` an erased `Ord`'s impl compares by: the impl's `Comparing`.
public enum ErasedOrdComparing<Source: ErasedOrd>: ErasedPartialOrd {
    public typealias Value = Source.Value
    public typealias Other = Source.Value

    public static var erased: any PartialOrdWitness.Type { erasedComparing(Source.erased) }
}

func erasedComparing<Witness: OrdWitness>(_ witness: Witness.Type) -> any PartialOrdWitness.Type {
    Witness.Comparing.self
}

/// `Hash` of such a value.
public protocol ErasedHash: HashWitness {
    static var erased: any HashWitness.Type { get }
}

extension ErasedHash {
    public static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try erasedHash(erased, value, state, hashing)
    }

    public static func hashSlice<State, Hashing: HasherWitness>(
        _ values: ArraySlice<Value>, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        try erasedHashSlice(erased, values, state, hashing)
    }
}

func erasedHash<Witness: HashWitness, Value, Hashing: HasherWitness>(
    _ witness: Witness.Type, _ value: Value, _ state: MutRef<Hashing.Value>,
    _ hashing: Hashing.Type
) throws(Panic) {
    try Witness.hash(castOrAbort(value, Witness.Value.self, "Witness.Value"), state, hashing)
}

func erasedHashSlice<Witness: HashWitness, Value, Hashing: HasherWitness>(
    _ witness: Witness.Type, _ values: ArraySlice<Value>, _ state: MutRef<Hashing.Value>,
    _ hashing: Hashing.Type
) throws(Panic) {
    let held = ArraySlice(values.map { (value: Value) in castOrAbort(value, Witness.Value.self, "Witness.Value") })
    try Witness.hashSlice(held, state, hashing)
}

/// `Default` of such a value.
public protocol ErasedDefault: DefaultWitness {
    static var erased: any DefaultWitness.Type { get }
}

extension ErasedDefault {
    public static func `default`() throws(Panic) -> Value {
        try erasedDefault(erased, Value.self)
    }
}

func erasedDefault<Witness: DefaultWitness, Value>(
    _ witness: Witness.Type, _ value: Value.Type
) throws(Panic) -> Value {
    castOrAbort(try Witness.default(), Value.self, "Value")
}

/// `Copy` of such a value.
public protocol ErasedCopy: CopyWitness {
    static var erased: any CopyWitness.Type { get }
}

extension ErasedCopy {
    public static func copy(_ value: Value) -> Value {
        erasedCopy(erased, value)
    }
}

func erasedCopy<Witness: CopyWitness, Value>(_ witness: Witness.Type, _ value: Value) -> Value {
    castOrAbort(Witness.copy(castOrAbort(value, Witness.Value.self, "Witness.Value")), Value.self, "Value")
}
