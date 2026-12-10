/// `mem::Discriminant<T>`: a type-erased value of the integer Rust uses for an enum's
/// discriminant. Generic code learns that integer from the type layout it is handed.
public struct Discriminant: Equatable, Sendable {
    enum IntegerValue: Equatable, Sendable {
        case i8(Int8), i16(Int16), i32(Int32), i64(Int64), i128(Int128), isize(Swift.Int)
        case u8(UInt8), u16(UInt16), u32(UInt32), u64(UInt64), u128(UInt128), usize(Swift.UInt)
    }

    let value: IntegerValue

    public init(_ value: Int8) { self.value = .i8(value) }
    public init(_ value: Int16) { self.value = .i16(value) }
    public init(_ value: Int32) { self.value = .i32(value) }
    public init(_ value: Int64) { self.value = .i64(value) }
    public init(_ value: Int128) { self.value = .i128(value) }
    public init(_ value: Swift.Int) { self.value = .isize(value) }
    public init(_ value: UInt8) { self.value = .u8(value) }
    public init(_ value: UInt16) { self.value = .u16(value) }
    public init(_ value: UInt32) { self.value = .u32(value) }
    public init(_ value: UInt64) { self.value = .u64(value) }
    public init(_ value: UInt128) { self.value = .u128(value) }
    public init(_ value: Swift.UInt) { self.value = .usize(value) }

    public typealias Clone = Copied<Discriminant>
    public typealias Copy = Copied<Discriminant>
    public typealias PartialEq = Primitive<Discriminant>

    public enum Hash: HashWitness {
        public typealias Value = Discriminant

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Discriminant, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value.value {
            case .i8(let inner): try Hashing.writeI8(state, inner)
            case .i16(let inner): try Hashing.writeI16(state, inner)
            case .i32(let inner): try Hashing.writeI32(state, inner)
            case .i64(let inner): try Hashing.writeI64(state, inner)
            case .i128(let inner): try Hashing.writeI128(state, inner)
            case .isize(let inner): try Hashing.writeIsize(state, inner)
            case .u8(let inner): try Hashing.writeU8(state, inner)
            case .u16(let inner): try Hashing.writeU16(state, inner)
            case .u32(let inner): try Hashing.writeU32(state, inner)
            case .u64(let inner): try Hashing.writeU64(state, inner)
            case .u128(let inner): try Hashing.writeU128(state, inner)
            case .usize(let inner): try Hashing.writeUsize(state, inner)
            }
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Discriminant

        public static func fmt(_ value: Discriminant, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("Discriminant"),
                [DynDebug { (inner: Formatter) throws(Panic) in try write(value.value, inner) }])
        }

        static func write(_ value: IntegerValue, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .i8(let inner): try Integer<Int8>.Debug.fmt(inner, formatter)
            case .i16(let inner): try Integer<Int16>.Debug.fmt(inner, formatter)
            case .i32(let inner): try Integer<Int32>.Debug.fmt(inner, formatter)
            case .i64(let inner): try Integer<Int64>.Debug.fmt(inner, formatter)
            case .i128(let inner): try Integer<Int128>.Debug.fmt(inner, formatter)
            case .isize(let inner): try Integer<Swift.Int>.Debug.fmt(inner, formatter)
            case .u8(let inner): try Integer<UInt8>.Debug.fmt(inner, formatter)
            case .u16(let inner): try Integer<UInt16>.Debug.fmt(inner, formatter)
            case .u32(let inner): try Integer<UInt32>.Debug.fmt(inner, formatter)
            case .u64(let inner): try Integer<UInt64>.Debug.fmt(inner, formatter)
            case .u128(let inner): try Integer<UInt128>.Debug.fmt(inner, formatter)
            case .usize(let inner): try Integer<Swift.UInt>.Debug.fmt(inner, formatter)
            }
        }
    }
}

/// The discriminants of a concrete type, carried by its generated layout.
public struct DiscriminantLayout: Sendable {
    let variants: [(name: Swift.String, value: Discriminant)]

    public init(
        kind: Swift.String, names: [Swift.String], magnitudes: [UInt128], negatives: [Swift.Bool]
    ) {
        variants = zip(names, zip(magnitudes, negatives)).map { (name, parts) in
            (name, DiscriminantLayout.value(kind, parts.0, parts.1))
        }
    }

    public static let zero = DiscriminantLayout(
        kind: "u8", names: [], magnitudes: [], negatives: [])

    public func of(_ source: Any) -> Discriminant {
        guard !variants.isEmpty else { return Discriminant(UInt8(0)) }
        let mirror = Mirror(reflecting: source)
        let described = Swift.String(describing: source)
        let name = mirror.children.first?.label ?? described.split(whereSeparator: {value in 
            value == "(" || value == " "
        }).first.map(Swift.String.init) ?? described
        if let found = variants.first(where: { value in value.name.lowercased() == name.lowercased() }) {
            return found.value
        }
        if described == "nil", let none = variants.first(where: { value in value.name == "None" }) {
            return none.value
        }
        return variants[0].value
    }

    static func value(_ kind: Swift.String, _ magnitude: UInt128, _ negative: Swift.Bool) -> Discriminant {
        let signed = negative
            ? Int128(bitPattern: UInt128(0) &- magnitude)
            : Int128(bitPattern: magnitude)
        switch kind {
        case "i8": return Discriminant(Int8(truncatingIfNeeded: signed))
        case "i16": return Discriminant(Int16(truncatingIfNeeded: signed))
        case "i32": return Discriminant(Int32(truncatingIfNeeded: signed))
        case "i64": return Discriminant(Int64(truncatingIfNeeded: signed))
        case "i128": return Discriminant(signed)
        case "isize": return Discriminant(Swift.Int(truncatingIfNeeded: signed))
        case "u16": return Discriminant(UInt16(truncatingIfNeeded: magnitude))
        case "u32": return Discriminant(UInt32(truncatingIfNeeded: magnitude))
        case "u64": return Discriminant(UInt64(truncatingIfNeeded: magnitude))
        case "u128": return Discriminant(magnitude)
        case "usize": return Discriminant(Swift.UInt(truncatingIfNeeded: magnitude))
        default: return Discriminant(UInt8(truncatingIfNeeded: magnitude))
        }
    }
}
