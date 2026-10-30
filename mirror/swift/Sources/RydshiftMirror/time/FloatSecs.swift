/// `time::TryFromFloatSecsError`: seconds a duration cannot hold.
public struct TryFromFloatSecsError: Equatable {
    public enum Kind: Equatable {
        case negative
        case overflowOrNan
    }

    public let kind: Kind

    var message: Swift.String {
        switch kind {
        case .negative: "cannot convert float seconds to Duration: value is negative"
        case .overflowOrNan:
            "cannot convert float seconds to Duration: value is either too big or NaN"
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryFromFloatSecsError

        public static func fmt(_ value: TryFromFloatSecsError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array(value.message.utf8))
        }
    }

    /// As its derive writes it: a struct of the kind, a variant of no fields.
    public enum Debug: DebugWitness {
        public typealias Value = TryFromFloatSecsError

        public static func fmt(_ value: TryFromFloatSecsError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            let kind: StaticString = switch value.kind {
            case .negative: "Negative"
            case .overflowOrNan: "OverflowOrNan"
            }
            return try Formatter.debugStruct(
                formatter, Str("TryFromFloatSecsError"),
                [(Str("kind"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str(kind)) })])
        }
    }

    public typealias Clone = Copied<TryFromFloatSecsError>
    public typealias PartialEq = Primitive<TryFromFloatSecsError>
}

extension RustDuration {
    public static func tryFromSecsF64(_ secs: Double) -> RustResult<RustDuration, TryFromFloatSecsError> {
        fromBits(
            negative: secs < 0, bits: secs.bitPattern, mantissaBits: 52, exponentBits: 11, offset: 44)
    }

    public static func tryFromSecsF32(_ secs: Float) -> RustResult<RustDuration, TryFromFloatSecsError> {
        fromBits(
            negative: secs < 0, bits: UInt64(secs.bitPattern), mantissaBits: 23, exponentBits: 8,
            offset: 41)
    }

    /// Rust's `try_from_secs!`: the duration nearest a float of `bits`, a tie to the even
    /// nanosecond, computed on the float's bits as Rust's is.
    static func fromBits(
        negative: Swift.Bool, bits: UInt64, mantissaBits: Int, exponentBits: Int, offset: Int
    ) -> RustResult<RustDuration, TryFromFloatSecsError> {
        if negative { return .err(TryFromFloatSecsError(kind: .negative)) }
        let minimum = 1 - (1 << exponentBits) / 2
        let mask: UInt64 = (1 << mantissaBits) - 1
        let mantissa = (bits & mask) | (mask + 1)
        let exponent = Int((bits >> mantissaBits) & ((1 << exponentBits) - 1)) + minimum
        /// The nanoseconds of the fraction `nanos >> shift`, rounded to the nearest, a tie to even.
        func rounded(_ nanos: UInt128, _ shift: Int) -> UInt32 {
            let truncated = UInt32(nanos >> shift)
            let half: UInt128 = 1 << (shift - 1)
            let rest = nanos & ((1 << shift) - 1)
            let up = nanos & half != 0 && !(truncated & 1 == 0 && rest == half)
            return up ? truncated + 1 : truncated
        }
        if exponent < -31 { return .ok(.ZERO) }
        if exponent < 0 {
            let fraction = UInt128(mantissa) << (offset + exponent)
            let nanos = rounded(UInt128(nanosPerSecond) * fraction, mantissaBits + offset)
            return .ok(nanos == nanosPerSecond ? .SECOND : RustDuration(secs: 0, nanos: nanos))
        }
        if exponent < mantissaBits {
            let secs = mantissa >> (mantissaBits - exponent)
            let fraction = UInt128((mantissa << exponent) & mask)
            let nanos = rounded(UInt128(nanosPerSecond) * fraction, mantissaBits)
            return .ok(
                nanos == nanosPerSecond
                    ? RustDuration(secs: secs + 1, nanos: 0) : RustDuration(secs: secs, nanos: nanos))
        }
        if exponent < 64 { return .ok(RustDuration(secs: mantissa << (exponent - mantissaBits), nanos: 0)) }
        return .err(TryFromFloatSecsError(kind: .overflowOrNan))
    }
}
