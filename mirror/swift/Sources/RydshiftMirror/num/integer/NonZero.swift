// `num::NonZero`'s own functions, of the integer a `NonZero` is held as: what the integer has no
// counterpart of, each as the standard library computes it.

extension Integer {
    /// `NonZero::ilog2` of an unsigned integer, which holds no zero, so it never panics.
    public static func nonZeroIlog2(_ value: Number) -> UInt32 {
        UInt32(Number.bitWidth - 1 - value.leadingZeroBitCount)
    }

    /// `NonZero::ilog10` of the same.
    public static func nonZeroIlog10(_ value: Number) -> UInt32 {
        Integer<Number.Magnitude>.logarithm(value.magnitude, 10)
    }

    /// `NonZero::midpoint` of an unsigned width: `(lhs + rhs) / 2` rounded down, as the standard
    /// library's `((lhs ^ rhs) >> 1) + (lhs & rhs)`, which never overflows.
    @inlinable
    public static func nonZeroMidpoint(_ lhs: Number, _ rhs: Number) -> Number {
        ((lhs ^ rhs) >> 1) &+ (lhs & rhs)
    }

    /// `NonZero::div_ceil` of an unsigned width: `(lhs - 1) / rhs + 1`. Neither is zero, so the
    /// subtraction never wraps, the division never traps and the sum never overflows.
    @inlinable
    public static func nonZeroDivCeil(_ lhs: Number, _ rhs: Number) -> Number {
        (lhs &- 1) / rhs &+ 1
    }

    /// `NonZero::from_str`: the integer's parse, whose errors come first, then a zero it reads
    /// refused as `Zero`.
    @inlinable
    public static func nonZeroFromStr(_ text: Str) -> RustResult<Number, ParseIntError> {
        switch fromStr(text) {
        case .ok(let value) where value == 0: .err(ParseIntError(.zero))
        case let parsed: parsed
        }
    }

    /// `NonZero::from_str_radix`: the integer's, whose errors and radix panic come first, then
    /// a zero it reads refused as `Zero`.
    @inlinable
    public static func nonZeroFromStrRadix(_ text: Str, _ radix: UInt32) throws(Panic)
        -> RustResult<Number, ParseIntError>
    {
        switch try fromStrRadix(text, radix) {
        case .ok(let value) where value == 0: .err(ParseIntError(.zero))
        case let parsed: parsed
        }
    }

    /// `NonZero::try_from` of the integer: the value where it is not zero, and
    /// `TryFromIntError(Zero)` where it is.
    @inlinable
    public static func nonZeroTryFrom(_ value: Number) -> RustResult<Number, TryFromIntError> {
        value == 0 ? .err(TryFromIntError(.zero)) : .ok(value)
    }

    /// `FromStr` of a `NonZero` of the integer.
    public enum NonZeroFromStr: FromStrWitness {
        public typealias Value = Number
        public typealias Err = ParseIntError

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: ParseIntError) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Number, ParseIntError> {
            Integer<Number>.nonZeroFromStr(text)
        }
    }

    /// `Neg` of a `NonZero` of a signed integer: the integer's negation, checked at the line of
    /// `NonZero`'s impl for the width, which tracks no caller and so ignores the one handed.
    public enum NonZeroNeg: NegWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func neg(_ value: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.neg(value, at: IntegerPanicLocations.nonZeroNeg(Number.self))
        }
    }

    /// `TryFrom` of the integer for a `NonZero` of it.
    public enum NonZeroTryFrom: TryFromWitness {
        public typealias Value = Number
        public typealias Source = Number
        public typealias Error = TryFromIntError

        /// Its error owns nothing with a destructor.
        public static func _dropError(_ error: TryFromIntError) throws(Panic) {}

        public static func tryFrom(_ value: Number) throws(Panic) -> RustResult<Number, TryFromIntError> {
            Integer<Number>.nonZeroTryFrom(value)
        }
    }
}
