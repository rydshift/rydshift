/// An integer's sign, its euclidean division, its roots and its logarithms, each as the
/// standard library's method of the same name.
extension Integer where T: SignedInteger, T.Magnitude: FixedWidthInteger & UnsignedInteger {
    /// `abs` with overflow checks: the negation of the least value overflows.
    @inlinable
    public static func abs(_ value: T) throws(Panic) -> T {
        value < 0 ? try neg(value, at: IntegerPanicLocations.abs(T.self)) : value
    }

    @inlinable
    public static func checkedAbs(_ value: T) -> T? {
        value < 0 ? checkedNeg(value) : value
    }

    @inlinable
    public static func wrappingAbs(_ value: T) -> T {
        value < 0 ? wrappingNeg(value) : value
    }

    @inlinable
    public static func saturatingAbs(_ value: T) -> T {
        value < 0 ? saturatingNeg(value) : value
    }

    @inlinable
    public static func overflowingAbs(_ value: T) -> (T, Swift.Bool) {
        (wrappingAbs(value), value == T.min)
    }

    @inlinable
    public static func unsignedAbs(_ value: T) -> T.Magnitude {
        value.magnitude
    }

    @inlinable
    public static func saturatingNeg(_ value: T) -> T {
        value == T.min ? T.max : -value
    }

    @inlinable
    public static func signum(_ value: T) -> T {
        value.signum()
    }

    @inlinable
    public static func isPositive(_ value: T) -> Swift.Bool {
        value > 0
    }

    @inlinable
    public static func isNegative(_ value: T) -> Swift.Bool {
        value < 0
    }

    @inlinable
    public static func divEuclid(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        let quotient = try div(lhs, rhs, at: location)
        if lhs % rhs < 0 { return rhs > 0 ? quotient &- 1 : quotient &+ 1 }
        return quotient
    }

    @inlinable
    public static func remEuclid(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        let remainder = try rem(lhs, rhs, at: location)
        return remainder < 0 ? remainder &+ wrappingAbs(rhs) : remainder
    }

    @inlinable
    public static func checkedDivEuclid(_ lhs: T, _ rhs: T) -> T? {
        if rhs == 0 || (lhs == T.min && rhs == -1) { return nil }
        let quotient = lhs / rhs
        if lhs % rhs < 0 { return rhs > 0 ? quotient &- 1 : quotient &+ 1 }
        return quotient
    }

    @inlinable
    public static func checkedRemEuclid(_ lhs: T, _ rhs: T) -> T? {
        if rhs == 0 || (lhs == T.min && rhs == -1) { return nil }
        let remainder = lhs % rhs
        return remainder < 0 ? remainder &+ wrappingAbs(rhs) : remainder
    }

    @inlinable
    public static func absDiff(_ lhs: T, _ rhs: T) -> T.Magnitude {
        lhs < rhs
            ? T.Magnitude(truncatingIfNeeded: rhs) &- T.Magnitude(truncatingIfNeeded: lhs)
            : T.Magnitude(truncatingIfNeeded: lhs) &- T.Magnitude(truncatingIfNeeded: rhs)
    }

    @inlinable
    public static func checkedIsqrt(_ value: T) -> T? {
        value < 0 ? nil : T(truncatingIfNeeded: Integer<T.Magnitude>.root(value.magnitude))
    }

    @inlinable
    public static func isqrt(_ value: T, at location: Location) throws(Panic) -> T {
        guard let root = checkedIsqrt(value) else {
            try Panics.raise("argument of integer square root cannot be negative", at: location)
        }
        return root
    }

    @inlinable
    public static func checkedIlog(_ value: T, _ base: T) -> UInt32? {
        if value <= 0 || base <= 1 { return nil }
        return Integer<T.Magnitude>.logarithm(value.magnitude, base.magnitude)
    }

    @inlinable
    public static func checkedIlog2(_ value: T) -> UInt32? {
        value <= 0 ? nil : Integer<T.Magnitude>.logarithm2(value.magnitude)
    }

    @inlinable
    public static func checkedIlog10(_ value: T) -> UInt32? {
        value <= 0 ? nil : Integer<T.Magnitude>.logarithm(value.magnitude, 10)
    }

    @inlinable
    public static func ilog(_ value: T, _ base: T, at location: Location) throws(Panic) -> UInt32 {
        if base < 2 { try Panics.raise("base of integer logarithm must be at least 2", at: location) }
        guard let logarithm = checkedIlog(value, base) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog2(_ value: T, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog2(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog10(_ value: T, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog10(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }
}

extension Integer where T: UnsignedInteger {
    @inlinable
    public static func divEuclid(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        try div(lhs, rhs, at: location)
    }

    @inlinable
    public static func remEuclid(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        try rem(lhs, rhs, at: location)
    }

    @inlinable
    public static func checkedDivEuclid(_ lhs: T, _ rhs: T) -> T? {
        rhs == 0 ? nil : lhs / rhs
    }

    @inlinable
    public static func checkedRemEuclid(_ lhs: T, _ rhs: T) -> T? {
        rhs == 0 ? nil : lhs % rhs
    }

    @inlinable
    public static func absDiff(_ lhs: T, _ rhs: T) -> T {
        lhs < rhs ? rhs - lhs : lhs - rhs
    }

    @inlinable
    public static func isqrt(_ value: T) -> T {
        root(value)
    }

    @inlinable
    public static func checkedIlog(_ value: T, _ base: T) -> UInt32? {
        value == 0 || base <= 1 ? nil : logarithm(value, base)
    }

    @inlinable
    public static func checkedIlog2(_ value: T) -> UInt32? {
        value == 0 ? nil : logarithm2(value)
    }

    @inlinable
    public static func checkedIlog10(_ value: T) -> UInt32? {
        value == 0 ? nil : logarithm(value, 10)
    }

    @inlinable
    public static func ilog(_ value: T, _ base: T, at location: Location) throws(Panic) -> UInt32 {
        if base < 2 { try Panics.raise("base of integer logarithm must be at least 2", at: location) }
        guard let logarithm = checkedIlog(value, base) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog2(_ value: T, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog2(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    @inlinable
    public static func ilog10(_ value: T, at location: Location) throws(Panic) -> UInt32 {
        guard let logarithm = checkedIlog10(value) else { try Integer.nonpositive(at: location) }
        return logarithm
    }

    /// The greatest integer whose square is at most `value`, a bit of it at a time.
    @usableFromInline
    static func root(_ value: T) -> T {
        var remaining = value
        var root: T = 0
        var bit: T = 1 << (T.bitWidth - 2)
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
    static func logarithm(_ value: T, _ base: T) -> UInt32 {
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
    static func logarithm2(_ value: T) -> UInt32 {
        UInt32(T.bitWidth - 1 - value.leadingZeroBitCount)
    }
}

extension Integer {
    /// Rust's panic for the logarithm of a number that is not positive.
    @usableFromInline
    static func nonpositive(at location: Location) throws(Panic) -> Never {
        try Panics.raise("argument of integer logarithm must be positive", at: location)
    }
}
