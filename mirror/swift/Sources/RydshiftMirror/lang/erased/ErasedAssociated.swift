/// A value of an associated type generic over parameters of its own, as generic code holds it: as
/// `Any`, since a protocol declares no associated type of its own parameters. Its glue, and the
/// witness of each of its type's bounds, are the impl's of the type the value is, which an enum
/// the module declares for each finds through the impl's witness (`erased`), and each of these
/// forwards to that one, each value read back as the type the impl's takes, and what it gives as
/// the type the enum's says. The two agree on every type but where the enum's is `Any`, which
/// holds a value of the impl's.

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
    try Glue.drop(castOrAbort(value, Glue.Value.self, "Glue.Value"))
}

/// `Held`'s glue of a value of `Target`, which holds a value of `Held`'s: what an erased witness
/// hands the impl's, which takes the glue of its own type.
public enum RecastGlue<Held: DropGlue, Target>: DropGlue {
    public typealias Value = Target

    public static func drop(_ value: Target) throws(Panic) {
        try Held.drop(castOrAbort(value, Held.Value.self, "Held.Value"))
    }
}

extension MutRef {
    /// This place as one of `Held`, which the values it holds are: what reads it reads the value
    /// back as `Held`, and what writes it writes the value it is handed.
    public func recast<Held>(_ held: Held.Type) -> MutRef<Held> {
        let source = self
        guard let exchange else {
            return MutRef<Held>(
                get: { castOrAbort(source.value, Held.self, "Held") },
                set: { (written: Held) in source.value = castOrAbort(written, Element.self, "Element")})
        }
        return MutRef<Held>(
            get: { castOrAbort(source.value, Held.self, "Held") },
            set: { (written: Held) in source.value = castOrAbort(written, Element.self, "Element")},
            exchange: { (written: Held) in castOrAbort(exchange(castOrAbort(written, Element.self, "Element")), Held.self, "Held") })
    }
}

/// `Clone` of such a value.
public protocol ErasedClone: CloneWitness {
    static var erased: any CloneWitness.Type { get }
}

extension ErasedClone {
    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        try erasedClone(erased, value, location)
    }

    public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
        try erasedCloneFrom(erased, &value, source, location)
    }

    public static func cloneFrom(_ value: MutRef<Value>, _ source: Value, at location: Location) throws(Panic) {
        try erasedCloneFrom(erased, value, source, location)
    }
}

func erasedClone<Witness: CloneWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ location: Location
) throws(Panic) -> Value {
    castOrAbort(try Witness.clone(castOrAbort(value, Witness.Value.self, "Witness.Value"), at: location), Value.self, "Value")
}

/// The impl's `clone_from`, writing the target back however it ends.
func erasedCloneFrom<Witness: CloneWitness, Value>(
    _ witness: Witness.Type, _ value: inout Value, _ source: Value, _ location: Location
) throws(Panic) {
    var held = castOrAbort(value, Witness.Value.self, "Witness.Value")
    defer { value = castOrAbort(held, Value.self, "Value")}
    try Witness.cloneFrom(&held, castOrAbort(source, Witness.Value.self, "Witness.Value"), at: location)
}

func erasedCloneFrom<Witness: CloneWitness, Value>(
    _ witness: Witness.Type, _ value: MutRef<Value>, _ source: Value, _ location: Location
) throws(Panic) {
    try Witness.cloneFrom(value.recast(Witness.Value.self), castOrAbort(source, Witness.Value.self, "Witness.Value"), at: location)
}

/// `Debug` of such a value.
public protocol ErasedDebug: DebugWitness {
    static var erased: any DebugWitness.Type { get }
}

extension ErasedDebug {
    public static var isTrustedRandomAccess: Swift.Bool { erased.isTrustedRandomAccess }

    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedDebug(erased, value, formatter)
    }
}

func erasedDebug<Witness: DebugWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

/// `Display` of such a value.
public protocol ErasedDisplay: DisplayWitness {
    static var erased: any DisplayWitness.Type { get }
}

extension ErasedDisplay {
    public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try erasedDisplay(erased, value, formatter)
    }

    public static func _toString(_ value: Value) throws(Panic) -> RustString {
        try erasedToString(erased, value)
    }
}

func erasedDisplay<Witness: DisplayWitness, Value>(
    _ witness: Witness.Type, _ value: Value, _ formatter: Formatter
) throws(Panic) -> FmtResult {
    try Witness.fmt(castOrAbort(value, Witness.Value.self, "Witness.Value"), formatter)
}

func erasedToString<Witness: DisplayWitness, Value>(_ witness: Witness.Type, _ value: Value) throws(Panic) -> RustString {
    try Witness._toString(castOrAbort(value, Witness.Value.self, "Witness.Value"))
}

/// `ToString` of such a value.
public protocol ErasedToString: ToStringWitness {
    static var erased: any ToStringWitness.Type { get }
}

extension ErasedToString {
    public static func toString(_ value: Value) throws(Panic) -> RustString {
        try erasedText(erased, value)
    }
}

func erasedText<Witness: ToStringWitness, Value>(_ witness: Witness.Type, _ value: Value) throws(Panic) -> RustString {
    try Witness.toString(castOrAbort(value, Witness.Value.self, "Witness.Value"))
}
