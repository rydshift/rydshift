/// A value of an associated type generic over parameters of its own, as generic code holds it: as
/// `Any`, since a protocol declares no associated type of its own parameters. Its glue, and the
/// witness of each of its type's bounds, are the impl's of the type the value is, which an enum
/// the module declares for each finds through the impl's witness (`erased`), and each of these
/// forwards to that one, the value read back as that type.

/// Glue of such a value.
public protocol ErasedGlue: DropGlue where Value == Any {
    static var erased: any DropGlue.Type { get }
}

extension ErasedGlue {
    public static func drop(_ value: Any) throws(Panic) {
        try erasedDrop(erased, value)
    }
}

func erasedDrop<Glue: DropGlue>(_ glue: Glue.Type, _ value: Any) throws(Panic) {
    try Glue.drop(value as! Glue.Value)
}

/// `Clone` of such a value.
public protocol ErasedClone: CloneWitness where Value == Any {
    static var erased: any CloneWitness.Type { get }
}

extension ErasedClone {
    public static func clone(_ value: Any, at location: Location) throws(Panic) -> Any {
        try erasedClone(erased, value, location)
    }

    public static func cloneFrom(_ value: inout Any, _ source: Any, at location: Location) throws(Panic) {
        try erasedCloneFrom(erased, &value, source, location)
    }
}

func erasedClone<Witness: CloneWitness>(
    _ witness: Witness.Type, _ value: Any, _ location: Location
) throws(Panic) -> Any {
    try Witness.clone(value as! Witness.Value, at: location)
}

/// The impl's `clone_from`, writing the target back however it ends.
func erasedCloneFrom<Witness: CloneWitness>(
    _ witness: Witness.Type, _ value: inout Any, _ source: Any, _ location: Location
) throws(Panic) {
    var held = value as! Witness.Value
    defer { value = held }
    try Witness.cloneFrom(&held, source as! Witness.Value, at: location)
}

/// `Debug` of such a value.
public protocol ErasedDebug: DebugWitness where Value == Any {
    static var erased: any DebugWitness.Type { get }
}

extension ErasedDebug {
    public static var isTrustedRandomAccess: Swift.Bool { erased.isTrustedRandomAccess }

    public static func fmt(_ value: Any, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedDebug(erased, value, formatter)
    }
}

func erasedDebug<Witness: DebugWitness>(
    _ witness: Witness.Type, _ value: Any, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(value as! Witness.Value, formatter)
}

/// `Display` of such a value.
public protocol ErasedDisplay: DisplayWitness where Value == Any {
    static var erased: any DisplayWitness.Type { get }
}

extension ErasedDisplay {
    public static func fmt(_ value: Any, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedDisplay(erased, value, formatter)
    }

    public static func _toString(_ value: Any) throws(Panic) -> RustString {
        try erasedToString(erased, value)
    }
}

func erasedDisplay<Witness: DisplayWitness>(
    _ witness: Witness.Type, _ value: Any, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(value as! Witness.Value, formatter)
}

func erasedToString<Witness: DisplayWitness>(_ witness: Witness.Type, _ value: Any) throws(Panic) -> RustString {
    try Witness._toString(value as! Witness.Value)
}
