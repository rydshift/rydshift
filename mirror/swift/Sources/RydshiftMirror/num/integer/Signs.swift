/// An integer's sign, its euclidean division, its roots and its logarithms, each as the
/// standard library's method of the same name.
extension Integer where Number: SignedInteger, Number.Magnitude: FixedWidthInteger & UnsignedInteger {
    /// `abs` with overflow checks: the negation of the least value overflows.
    @inlinable
    public static func abs(_ value: Number) throws(Panic) -> Number {
        value < 0 ? try neg(value, at: IntegerPanicLocations.abs(Number.self)) : value
    }

    @inlinable
    public static func checkedAbs(_ value: Number) -> Number? {
        value < 0 ? checkedNeg(value) : value
    }

    @inlinable
    public static func wrappingAbs(_ value: Number) -> Number {
        value < 0 ? wrappingNeg(value) : value
    }

    @inlinable
    public static func saturatingAbs(_ value: Number) -> Number {
        value < 0 ? saturatingNeg(value) : value
    }

    @inlinable
    public static func overflowingAbs(_ value: Number) -> (Number, Swift.Bool) {
        (wrappingAbs(value), value == Number.min)
    }

    @inlinable
    public static func unsignedAbs(_ value: Number) -> Number.Magnitude {
        value.magnitude
    }

    @inlinable
    public static func saturatingNeg(_ value: Number) -> Number {
        value == Number.min ? Number.max : -value
    }

    @inlinable
    public static func signum(_ value: Number) -> Number {
        value.signum()
    }

    @inlinable
    public static func isPositive(_ value: Number) -> Swift.Bool {
        value > 0
    }

    @inlinable
    public static func isNegative(_ value: Number) -> Swift.Bool {
        value < 0
    }

    @inlinable
    public static func divEuclid(_ lhs: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
        let quotient = try div(lhs, rhs, at: location)
        if lhs % rhs < 0 { return rhs > 0 ? quotient &- 1 : quotient &+ 1 }
        return quotient
    }

    @inlinable
    public static func remEuclid(_ lhs: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
        let remainder = try rem(lhs, rhs, at: location)
        return remainder < 0 ? remainder &+ wrappingAbs(rhs) : remainder
    }

    @inlinable
    public static func checkedDivEuclid(_ lhs: Number, _ rhs: Number) -> Number? {
        if rhs == 0 || (lhs == Number.min && rhs == -1) { return nil }
        let quotient = lhs / rhs
        if lhs % rhs < 0 { return rhs > 0 ? quotient &- 1 : quotient &+ 1 }
        return quotient
    }

    @inlinable
    public static func checkedRemEuclid(_ lhs: Number, _ rhs: Number) -> Number? {
        if rhs == 0 || (lhs == Number.min && rhs == -1) { return nil }
        let remainder = lhs % rhs
        return remainder < 0 ? remainder &+ wrappingAbs(rhs) : remainder
    }

    @inlinable
    public static func absDiff(_ lhs: Number, _ rhs: Number) -> Number.Magnitude {
        lhs < rhs
            ? Number.Magnitude(truncatingIfNeeded: rhs) &- Number.Magnitude(truncatingIfNeeded: lhs)
            : Number.Magnitude(truncatingIfNeeded: lhs) &- Number.Magnitude(truncatingIfNeeded: rhs)
    }

    @inlinable
    public static func checkedIsqrt(_ value: Number) -> Number? {
        value < 0 ? nil : Number(truncatingIfNeeded: Integer<Number.Magnitude>.root(value.magnitude))
    }

    @inlinable
    public static func isqrt(_ value: Number, at location: Location) throws(Panic) -> Number {
        guard let root = checkedIsqrt(value) else {
            try Panics.raise("argument of integer square root cannot be negative", at: location)
        }
        return root
    }

    @inlinable
    public static func checkedIlog(_ value: Number, _ base: Number) -> UInt32? {
        if value <= 0 || base <= 1 { return nil }
        return Integer<Number.Magnitude>.logarithm(value.magnitude, base.magnitude)
    }

    @inlinable
    public static func checkedIlog2(_ value: Number) -> UInt32? {
        value <= 0 ? nil : Integer<Number.Magnitude>.logarithm2(value.magnitude)
    }

    @inlinable
    public static func checkedIlog10(_ value: Number) -> UInt32? {
        value <= 0 ? nil : Integer<Number.Magnitude>.logarithm(value.magnitude, 10)
    }

    @inlinable
    public static func ilog(_ value: Number, _ base: Number, at location: Location) throws(Panic) -> UInt32 {
        if base < 2 { try Panics.raise("base of integer logarithm must be at least 2", at: location) }
        guard let logarithm = checkedIlog(value, base) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog2(_ value: Number, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog2(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog10(_ value: Number, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog10(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }
}

extension Integer where Number: UnsignedInteger {
    @inlinable
    public static func divEuclid(_ lhs: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
        try div(lhs, rhs, at: location)
    }

    @inlinable
    public static func remEuclid(_ lhs: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
        try rem(lhs, rhs, at: location)
    }

    @inlinable
    public static func checkedDivEuclid(_ lhs: Number, _ rhs: Number) -> Number? {
        rhs == 0 ? nil : lhs / rhs
    }

    @inlinable
    public static func checkedRemEuclid(_ lhs: Number, _ rhs: Number) -> Number? {
        rhs == 0 ? nil : lhs % rhs
    }

    @inlinable
    public static func absDiff(_ lhs: Number, _ rhs: Number) -> Number {
        lhs < rhs ? rhs - lhs : lhs - rhs
    }

    @inlinable
    public static func isqrt(_ value: Number) -> Number {
        root(value)
    }

    @inlinable
    public static func checkedIlog(_ value: Number, _ base: Number) -> UInt32? {
        value == 0 || base <= 1 ? nil : logarithm(value, base)
    }

    @inlinable
    public static func checkedIlog2(_ value: Number) -> UInt32? {
        value == 0 ? nil : logarithm2(value)
    }

    @inlinable
    public static func checkedIlog10(_ value: Number) -> UInt32? {
        value == 0 ? nil : logarithm(value, 10)
    }

    @inlinable
    public static func ilog(_ value: Number, _ base: Number, at location: Location) throws(Panic) -> UInt32 {
        if base < 2 { try Panics.raise("base of integer logarithm must be at least 2", at: location) }
        guard let logarithm = checkedIlog(value, base) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog2(_ value: Number, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog2(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog10(_ value: Number, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog10(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    /// The greatest integer whose square is at most `value`, a bit of it at a time.
    @usableFromInline
    static func root(_ value: Number) -> Number {
        var remaining = value
        var root: Number = 0
        var bit: Number = 1 << (Number.bitWidth - 2)
        while bit > value { bit >>= 2 }
        while bit != 0 {
            if remaining >= root + bit {
                remaining -= root + bit
                root = (root >> 1) + bit
            } else {
                root >>= 1
            }
            bit >>= 2
        }
        return root
    }

    /// How many times `base`, at least two, divides into `value`, which is not zero.
    @usableFromInline
    static func logarithm(_ value: Number, _ base: Number) -> UInt32 {
        var remaining = value
        var count: UInt32 = 0
        while remaining >= base {
            remaining /= base
            count += 1
        }
        return count
    }

    /// The position of the highest bit of `value`, which is not zero.
    @usableFromInline
    static func logarithm2(_ value: Number) -> UInt32 {
        UInt32(Number.bitWidth - 1 - value.leadingZeroBitCount)
    }
}

extension Integer {
    /// Rust's panic for the logarithm of a number that is not positive.
    @usableFromInline
    static func nonpositive(at location: Location) throws(Panic) -> Never {
        try Panics.raise("argument of integer logarithm must be positive", at: location)
    }
}
