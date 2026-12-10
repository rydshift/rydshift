// The formatting traits of a radix, an exponent or an address of a value of an associated type
// generic over parameters of its own, which generic code holds as another type than the impl's
// (`ErasedAssociated.swift`): each forwards to the impl's.

/// `fmt::Octal` of such a value.
public protocol ErasedOctal: OctalWitness {
    static var erased: any OctalWitness.Type { get }
}

extension ErasedOctal {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedOctal(erased, value, formatter)
    }
}

func erasedOctal<Witness: OctalWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::LowerHex` of such a value.
public protocol ErasedLowerHex: LowerHexWitness {
    static var erased: any LowerHexWitness.Type { get }
}

extension ErasedLowerHex {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedLowerHex(erased, value, formatter)
    }
}

func erasedLowerHex<Witness: LowerHexWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::UpperHex` of such a value.
public protocol ErasedUpperHex: UpperHexWitness {
    static var erased: any UpperHexWitness.Type { get }
}

extension ErasedUpperHex {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedUpperHex(erased, value, formatter)
    }
}

func erasedUpperHex<Witness: UpperHexWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::Binary` of such a value.
public protocol ErasedBinary: BinaryWitness {
    static var erased: any BinaryWitness.Type { get }
}

extension ErasedBinary {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedBinary(erased, value, formatter)
    }
}

func erasedBinary<Witness: BinaryWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::LowerExp` of such a value.
public protocol ErasedLowerExp: LowerExpWitness {
    static var erased: any LowerExpWitness.Type { get }
}

extension ErasedLowerExp {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedLowerExp(erased, value, formatter)
    }
}

func erasedLowerExp<Witness: LowerExpWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::UpperExp` of such a value.
public protocol ErasedUpperExp: UpperExpWitness {
    static var erased: any UpperExpWitness.Type { get }
}

extension ErasedUpperExp {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedUpperExp(erased, value, formatter)
    }
}

func erasedUpperExp<Witness: UpperExpWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `fmt::Pointer` of such a value.
public protocol ErasedPointer: PointerWitness {
    static var erased: any PointerWitness.Type { get }
}

extension ErasedPointer {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedPointer(erased, value, formatter)
    }
}

func erasedPointer<Witness: PointerWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}
