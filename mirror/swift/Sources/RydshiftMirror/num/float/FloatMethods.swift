/// The inherent methods of `f32` and `f64`, each as the standard library's method of the same
/// name: what Rust computes itself is computed the same way, and what it asks the C library
/// for is asked of the same library.
extension Floating where Number: RustFloat {
    @inlinable public static func floor(_ value: Number) -> Number { value.rounded(.down) }
    @inlinable public static func ceil(_ value: Number) -> Number { value.rounded(.up) }
    @inlinable public static func round(_ value: Number) -> Number { value.rounded(.toNearestOrAwayFromZero) }
    @inlinable public static func roundTiesEven(_ value: Number) -> Number { value.rounded(.toNearestOrEven) }
    @inlinable public static func trunc(_ value: Number) -> Number { value.rounded(.towardZero) }
    @inlinable public static func fract(_ value: Number) -> Number { value - trunc(value) }
    @inlinable public static func abs(_ value: Number) -> Number { value.magnitude }
    @inlinable public static func sqrt(_ value: Number) -> Number { value.squareRoot() }
    @inlinable public static func recip(_ value: Number) -> Number { 1 / value }
    @inlinable public static func toDegrees(_ value: Number) -> Number { value * Number.degreesPerRadian }
    @inlinable public static func toRadians(_ value: Number) -> Number { value * Number.radiansPerDegree }

    @inlinable
    public static func copysign(_ value: Number, _ sign: Number) -> Number {
        Number(signOf: sign, magnitudeOf: value)
    }

    /// `abs_sub`, as libm's `fdim`: the difference where `value` is the greater, and a NaN through.
    @inlinable
    public static func absSub(_ value: Number, _ other: Number) -> Number {
        value <= other ? 0 : value - other
    }

    @inlinable
    public static func signum(_ value: Number) -> Number {
        value.isNaN ? Number.nan : copysign(1, value)
    }

    /// `self * a + b`, rounded once.
    @inlinable
    public static func mulAdd(_ value: Number, _ factor: Number, _ addend: Number) -> Number {
        addend.addingProduct(value, factor)
    }

    /// As compiler-rt's `__powidf2`, which LLVM's `powi` calls: a square for each bit of the
    /// exponent's magnitude, and the reciprocal of the product for a negative exponent.
    @inlinable
    public static func powi(_ base: Number, _ exponent: Int32) -> Number {
        var base = base
        var remaining = exponent.magnitude
        var product: Number = 1
        while true {
            if remaining & 1 != 0 { product *= base }
            remaining >>= 1
            if remaining == 0 { break }
            base *= base
        }
        return exponent < 0 ? 1 / product : product
    }

    @inlinable
    public static func divEuclid(_ value: Number, _ divisor: Number) -> Number {
        let quotient = trunc(value / divisor)
        if value.truncatingRemainder(dividingBy: divisor) < 0 {
            return divisor > 0 ? quotient - 1 : quotient + 1
        }
        return quotient
    }

    @inlinable
    public static func remEuclid(_ value: Number, _ divisor: Number) -> Number {
        let remainder = value.truncatingRemainder(dividingBy: divisor)
        return remainder < 0 ? remainder + divisor.magnitude : remainder
    }

    /// The lesser, or the one that is a number where the other is NaN. Of two that compare
    /// equal, as zeros of either sign do, the second, as LLVM's `minnum` gives it here.
    @inlinable
    public static func min(_ value: Number, _ other: Number) -> Number {
        if other.isNaN { return value }
        if value.isNaN { return other }
        return value < other ? value : other
    }

    @inlinable
    public static func max(_ value: Number, _ other: Number) -> Number {
        if other.isNaN { return value }
        if value.isNaN { return other }
        return value > other ? value : other
    }

    /// IEEE 754's `minimum`: NaN where either is, and negative zero below positive zero.
    @inlinable
    public static func minimum(_ value: Number, _ other: Number) -> Number {
        if value.isNaN || other.isNaN { return value + other }
        if value == other { return value.sign == .minus ? value : other }
        return value < other ? value : other
    }

    @inlinable
    public static func maximum(_ value: Number, _ other: Number) -> Number {
        if value.isNaN || other.isNaN { return value + other }
        if value == other { return value.sign == .plus ? value : other }
        return value > other ? value : other
    }

    /// `clamp`, whose bounds Rust asserts inside the library, at its own site for each width.
    @inlinable
    public static func clamp(_ value: Number, _ min: Number, _ max: Number) throws(Panic) -> Number {
        if !(min <= max) {
            let placeholder = { (argument: Int) in
                Piece.placeholder(
                    Placeholder(
                        argument: argument, fill: " ", align: nil, signPlus: false,
                        signMinus: false, alternate: false, zeroPad: false, debugHex: nil,
                        width: nil, precision: nil))
            }
            try Panics.raise(
                Arguments(
                    [
                        .literal("min > max, or either was NaN. min = "), placeholder(0),
                        .literal(", max = "), placeholder(1),
                    ],
                    [
                        Argument { (formatter: Formatter) throws(Panic) in
                            try Debug.fmt(min, formatter)
                        },
                        Argument { (formatter: Formatter) throws(Panic) in
                            try Debug.fmt(max, formatter)
                        },
                    ]), at: Number.self == Float.self
                        ? StdLocations.current.library.floatClampF32
                        : StdLocations.current.library.floatClampF64)
        }
        var clamped = value
        if clamped < min { clamped = min }
        if clamped > max { clamped = max }
        return clamped
    }

    @inlinable public static func isNan(_ value: Number) -> Swift.Bool { value.isNaN }
    @inlinable public static func classify(_ value: Number) -> Swift.String {
        switch value.floatingPointClass {
        case .signalingNaN, .quietNaN: "Nan"
        case .negativeInfinity, .positiveInfinity: "Infinite"
        case .negativeZero, .positiveZero: "Zero"
        case .negativeSubnormal, .positiveSubnormal: "Subnormal"
        case .negativeNormal, .positiveNormal: "Normal"
        @unknown default: "Nan"
        }
    }
    @inlinable public static func isInfinite(_ value: Number) -> Swift.Bool { value.isInfinite }
    @inlinable public static func isFinite(_ value: Number) -> Swift.Bool { value.isFinite }
    @inlinable public static func isNormal(_ value: Number) -> Swift.Bool { value.isNormal }
    @inlinable public static func isSubnormal(_ value: Number) -> Swift.Bool { value.isSubnormal }
    @inlinable public static func isSignPositive(_ value: Number) -> Swift.Bool { value.sign == .plus }
    @inlinable public static func isSignNegative(_ value: Number) -> Swift.Bool { value.sign == .minus }

    @inlinable public static func toBits(_ value: Number) -> Number.Bits { value.bits }
    @inlinable public static func fromBits(_ bits: Number.Bits) -> Number { Number(bits: bits) }

    /// IEEE 754's total order, of the bits read as a signed integer whose negative values have
    /// every bit but the sign flipped.
    @inlinable
    public static func totalCmp(_ value: Number, _ other: Number) -> Ordering {
        let flip = { (bits: Number.SignedBits) in
            bits ^ Number.SignedBits(truncatingIfNeeded: Number.Bits(truncatingIfNeeded: bits >> (Number.SignedBits.bitWidth - 1)) >> 1)
        }
        return Ordering.of(flip(value.signedBits), flip(other.signedBits))
    }

    /// The next value up, which for a NaN or positive infinity is the value itself.
    @inlinable public static func nextUp(_ value: Number) -> Number { value.nextUp }
    @inlinable public static func nextDown(_ value: Number) -> Number { value.nextDown }

    @inlinable public static func powf(_ base: Number, _ exponent: Number) -> Number { Number.cPow(base, exponent) }
    @inlinable public static func exp(_ value: Number) -> Number { Number.cExp(value) }
    @inlinable public static func exp2(_ value: Number) -> Number { Number.cExp2(value) }
    @inlinable public static func expM1(_ value: Number) -> Number { Number.cExpm1(value) }
    @inlinable public static func ln(_ value: Number) -> Number { Number.cLog(value) }
    @inlinable public static func ln1p(_ value: Number) -> Number { Number.cLog1p(value) }
    @inlinable public static func log(_ value: Number, _ base: Number) -> Number { Number.cLog(value) / Number.cLog(base) }
    @inlinable public static func log2(_ value: Number) -> Number { Number.cLog2(value) }
    @inlinable public static func log10(_ value: Number) -> Number { Number.cLog10(value) }
    @inlinable public static func cbrt(_ value: Number) -> Number { Number.cCbrt(value) }
    @inlinable public static func hypot(_ value: Number, _ other: Number) -> Number { Number.cHypot(value, other) }
    @inlinable public static func sin(_ value: Number) -> Number { Number.cSin(value) }
    @inlinable public static func cos(_ value: Number) -> Number { Number.cCos(value) }
    @inlinable public static func tan(_ value: Number) -> Number { Number.cTan(value) }
    @inlinable public static func asin(_ value: Number) -> Number { Number.cAsin(value) }
    @inlinable public static func acos(_ value: Number) -> Number { Number.cAcos(value) }
    @inlinable public static func atan(_ value: Number) -> Number { Number.cAtan(value) }
    @inlinable public static func atan2(_ value: Number, _ other: Number) -> Number { Number.cAtan2(value, other) }
    @inlinable public static func sinCos(_ value: Number) -> (Number, Number) { (Number.cSin(value), Number.cCos(value)) }
    @inlinable public static func sinh(_ value: Number) -> Number { Number.cSinh(value) }
    @inlinable public static func cosh(_ value: Number) -> Number { Number.cCosh(value) }
    @inlinable public static func tanh(_ value: Number) -> Number { Number.cTanh(value) }
    @inlinable public static func asinh(_ value: Number) -> Number { Number.cAsinh(value) }
    @inlinable public static func acosh(_ value: Number) -> Number { Number.cAcosh(value) }

    /// Computed by Rust itself, from `ln_1p`.
    @inlinable
    public static func atanh(_ value: Number) -> Number {
        0.5 * Number.cLog1p((2 * value) / (1 - value))
    }
}
