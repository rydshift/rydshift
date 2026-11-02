/// `core::time::Duration`: whole seconds, and the nanoseconds of the second, below a billion.
public struct RustDuration: Comparable, Sendable {
    public let secs: UInt64
    public let nanos: UInt32

    static let nanosPerSecond: UInt32 = 1_000_000_000
    static let nanosPerMilli: UInt32 = 1_000_000
    static let nanosPerMicro: UInt32 = 1_000
    /// The nanoseconds `MAX` holds: below 2^94, so every sum of two fits a `UInt128`.
    static let maxNanos = UInt128(UInt64.max) * UInt128(nanosPerSecond) + 999_999_999

    /// A duration of `secs` and `nanos`, which is below a billion.
    init(secs: UInt64, nanos: UInt32) {
        self.secs = secs
        self.nanos = nanos
    }

    /// The duration of `total` nanoseconds, which is at most `MAX`'s.
    init(total: UInt128) {
        let (secs, nanos) = total.quotientAndRemainder(dividingBy: UInt128(Self.nanosPerSecond))
        self.init(secs: UInt64(secs), nanos: UInt32(nanos))
    }

    /// The nanoseconds it holds.
    var total: UInt128 { UInt128(secs) * UInt128(Self.nanosPerSecond) + UInt128(nanos) }

    public static func < (lhs: RustDuration, rhs: RustDuration) -> Swift.Bool {
        (lhs.secs, lhs.nanos) < (rhs.secs, rhs.nanos)
    }

    public static let ZERO = RustDuration(secs: 0, nanos: 0)
    public static let MAX = RustDuration(secs: .max, nanos: 999_999_999)
    public static let SECOND = RustDuration(secs: 1, nanos: 0)
    public static let MILLISECOND = RustDuration(secs: 0, nanos: nanosPerMilli)
    public static let MICROSECOND = RustDuration(secs: 0, nanos: nanosPerMicro)
    public static let NANOSECOND = RustDuration(secs: 0, nanos: 1)

    /// `Duration::new`: the nanoseconds past a second carried into the seconds.
    public static func new(_ secs: UInt64, _ nanos: UInt32) throws(Panic) -> RustDuration {
        if nanos < nanosPerSecond { return RustDuration(secs: secs, nanos: nanos) }
        let (carried, overflow) = secs.addingReportingOverflow(UInt64(nanos / nanosPerSecond))
        if overflow {
            try Panics.raise("adding carry-over seconds from nanoseconds should not exceed u64::MAX", at: StdLocations.current.library.durationNew)
        }
        return RustDuration(secs: carried, nanos: nanos % nanosPerSecond)
    }

    public static func fromSecs(_ secs: UInt64) -> RustDuration {
        RustDuration(secs: secs, nanos: 0)
    }

    public static func fromMillis(_ millis: UInt64) -> RustDuration {
        RustDuration(secs: millis / 1_000, nanos: UInt32(millis % 1_000) * nanosPerMilli)
    }

    public static func fromMicros(_ micros: UInt64) -> RustDuration {
        RustDuration(secs: micros / 1_000_000, nanos: UInt32(micros % 1_000_000) * nanosPerMicro)
    }

    public static func fromNanos(_ nanos: UInt64) -> RustDuration {
        let (secs, rest) = nanos.quotientAndRemainder(dividingBy: UInt64(nanosPerSecond))
        return RustDuration(secs: secs, nanos: UInt32(rest))
    }

    public func isZero() -> Swift.Bool { secs == 0 && nanos == 0 }
    public func asSecs() -> UInt64 { secs }
    public func subsecMillis() -> UInt32 { nanos / Self.nanosPerMilli }
    public func subsecMicros() -> UInt32 { nanos / Self.nanosPerMicro }
    public func subsecNanos() -> UInt32 { nanos }

    public func asMillis() -> UInt128 {
        UInt128(secs) * 1_000 + UInt128(nanos / Self.nanosPerMilli)
    }

    public func asMicros() -> UInt128 {
        UInt128(secs) * 1_000_000 + UInt128(nanos / Self.nanosPerMicro)
    }

    public func asNanos() -> UInt128 { total }

    public func asSecsF64() -> Double {
        Double(secs) + Double(nanos) / Double(Self.nanosPerSecond)
    }

    public func asSecsF32() -> Float {
        Float(secs) + Float(nanos) / Float(Self.nanosPerSecond)
    }

    public func checkedAdd(_ other: RustDuration) -> RustDuration? {
        let sum = total + other.total
        return sum > Self.maxNanos ? nil : RustDuration(total: sum)
    }

    public func checkedSub(_ other: RustDuration) -> RustDuration? {
        other > self ? nil : RustDuration(total: total - other.total)
    }

    /// `checked_mul`: the product of a duration and a `u32` is below 2^126.
    public func checkedMul(_ scalar: UInt32) -> RustDuration? {
        let product = total * UInt128(scalar)
        return product > Self.maxNanos ? nil : RustDuration(total: product)
    }

    public func checkedDiv(_ scalar: UInt32) -> RustDuration? {
        scalar == 0 ? nil : RustDuration(total: total / UInt128(scalar))
    }

    public func saturatingAdd(_ other: RustDuration) -> RustDuration { checkedAdd(other) ?? .MAX }
    public func saturatingSub(_ other: RustDuration) -> RustDuration { checkedSub(other) ?? .ZERO }
    public func saturatingMul(_ scalar: UInt32) -> RustDuration { checkedMul(scalar) ?? .MAX }

    public func absDiff(_ other: RustDuration) -> RustDuration {
        RustDuration(total: self > other ? total - other.total : other.total - total)
    }

    public func mulF64(_ scalar: Double) throws(Panic) -> RustDuration {
        try Self.fromSecsF64(scalar * asSecsF64())
    }

    public func divF64(_ scalar: Double) throws(Panic) -> RustDuration {
        try Self.fromSecsF64(asSecsF64() / scalar)
    }

    public func divDurationF64(_ other: RustDuration) -> Double {
        let nanos = Double(secs) * Double(Self.nanosPerSecond) + Double(self.nanos)
        let others = Double(other.secs) * Double(Self.nanosPerSecond) + Double(other.nanos)
        return nanos / others
    }

    public static func fromSecsF64(_ secs: Double) throws(Panic) -> RustDuration {
        switch tryFromSecsF64(secs) {
        case .ok(let duration): return duration
        case .err(let error): try Panics.raise("\(error.message)", at: StdLocations.current.library.durationFromSecsF64)
        }
    }

    public static func fromSecsF32(_ secs: Float) throws(Panic) -> RustDuration {
        switch tryFromSecsF32(secs) {
        case .ok(let duration): return duration
        case .err(let error): try Panics.raise("\(error.message)", at: StdLocations.current.library.durationFromSecsF32)
        }
    }

    public typealias Clone = Copied<RustDuration>
    public typealias Copy = Copied<RustDuration>
    public typealias PartialEq = Primitive<RustDuration>
    public typealias PartialOrd = Ordered<RustDuration>
    public typealias Ord = Ordered<RustDuration>

    /// As its derive writes it: the seconds, then the nanoseconds.
    public enum Hash: HashWitness {
        public typealias Value = RustDuration

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustDuration, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU64(state, value.secs)
            try Hashing.writeU32(state, value.nanos)
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = RustDuration
        public static func `default`() throws(Panic) -> RustDuration { .ZERO }
    }

    public enum Add: AddWitness {
        public typealias Value = RustDuration
        public typealias Rhs = RustDuration
        public typealias Output = RustDuration

        public static func add(_ value: RustDuration, _ other: RustDuration, at location: Location) throws(Panic)
            -> RustDuration
        {
            guard let sum = value.checkedAdd(other) else {
                try Panics.raise("adding durations should not exceed u64::MAX", at: StdLocations.current.library.durationAdd)
            }
            return sum
        }
    }

    public enum Sub: SubWitness {
        public typealias Value = RustDuration
        public typealias Rhs = RustDuration
        public typealias Output = RustDuration

        public static func sub(_ value: RustDuration, _ other: RustDuration, at location: Location) throws(Panic)
            -> RustDuration
        {
            guard let difference = value.checkedSub(other) else {
                try Panics.raise("subtracting durations should not be negative", at: StdLocations.current.library.durationSub)
            }
            return difference
        }
    }

    /// `Mul<u32>`.
    public enum Mul: MulWitness {
        public typealias Value = RustDuration
        public typealias Rhs = UInt32
        public typealias Output = RustDuration

        public static func mul(_ value: RustDuration, _ scalar: UInt32, at location: Location) throws(Panic)
            -> RustDuration
        {
            guard let product = value.checkedMul(scalar) else {
                try Panics.raise("multiplying duration by scalar should not exceed u64::MAX", at: StdLocations.current.library.durationMul)
            }
            return product
        }
    }

    /// `Mul<Duration>` of a `u32`, which multiplies as `Mul<u32>` of the duration does.
    public enum MulScalar: MulWitness {
        public typealias Value = UInt32
        public typealias Rhs = RustDuration
        public typealias Output = RustDuration

        public static func mul(_ scalar: UInt32, _ value: RustDuration, at location: Location) throws(Panic)
            -> RustDuration
        {
            try Mul.mul(value, scalar, at: StdLocations.current.library.durationMulScalar)
        }
    }

    /// `Div<u32>`.
    public enum Div: DivWitness {
        public typealias Value = RustDuration
        public typealias Rhs = UInt32
        public typealias Output = RustDuration

        public static func div(_ value: RustDuration, _ scalar: UInt32, at location: Location) throws(Panic)
            -> RustDuration
        {
            guard let quotient = value.checkedDiv(scalar) else {
                try Panics.raise("divisor should not be zero", at: location)
            }
            return quotient
        }
    }

    /// Each assigns what its operator gives, as Rust's impls do.
    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
}
