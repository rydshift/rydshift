/// The checked, wrapping, saturating and overflowing forms of an integer's arithmetic, each as
/// the standard library's method of the same name.
extension Integer {
    @inlinable
    public static func checkedAdd(_ lhs: T, _ rhs: T) -> T? {
        let (value, overflow) = lhs.addingReportingOverflow(rhs)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedSub(_ lhs: T, _ rhs: T) -> T? {
        let (value, overflow) = lhs.subtractingReportingOverflow(rhs)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedMul(_ lhs: T, _ rhs: T) -> T? {
        let (value, overflow) = lhs.multipliedReportingOverflow(by: rhs)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedDiv(_ lhs: T, _ rhs: T) -> T? {
        if rhs == 0 { return nil }
        let (value, overflow) = lhs.dividedReportingOverflow(by: rhs)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedRem(_ lhs: T, _ rhs: T) -> T? {
        if rhs == 0 { return nil }
        let (value, overflow) = lhs.remainderReportingOverflow(dividingBy: rhs)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedNeg(_ operand: T) -> T? {
        let (value, overflow) = T.zero.subtractingReportingOverflow(operand)
        return overflow ? nil : value
    }

    @inlinable
    public static func checkedShl(_ lhs: T, _ rhs: UInt32) -> T? {
        rhs < T.bitWidth ? lhs << rhs : nil
    }

    @inlinable
    public static func checkedShr(_ lhs: T, _ rhs: UInt32) -> T? {
        rhs < T.bitWidth ? lhs >> rhs : nil
    }

    /// As Rust's: each square is taken only while a bit of the exponent is left to read.
    @inlinable
    public static func checkedPow(_ base: T, _ exponent: UInt32) -> T? {
        if exponent == 0 { return 1 }
        var base = base
        var exponent = exponent
        var accumulated: T = 1
        while true {
            if exponent & 1 == 1 {
                guard let product = checkedMul(accumulated, base) else { return nil }
                accumulated = product
                if exponent == 1 { return accumulated }
            }
            exponent /= 2
            guard let square = checkedMul(base, base) else { return nil }
            base = square
        }
    }

    /// `pow` with overflow checks, which Rust's `strict_pow` reports as one overflow.
    @inlinable
    public static func pow(_ base: T, _ exponent: UInt32) throws(Panic) -> T {
        guard let value = checkedPow(base, exponent) else {
            try Panics.raise(
                "attempt to exponentiate with overflow", at: IntegerPanicLocations.pow(T.self))
        }
        return value
    }

    @inlinable
    public static func wrappingSub(_ lhs: T, _ rhs: T) -> T {
        lhs &- rhs
    }

    @inlinable
    public static func wrappingNeg(_ operand: T) -> T {
        0 &- operand
    }

    /// `/` that wraps the one quotient that overflows; a zero divisor still panics.
    @inlinable
    public static func wrappingDiv(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        if rhs == 0 { try Panics.raise("attempt to divide by zero", at: location) }
        return lhs.dividedReportingOverflow(by: rhs).partialValue
    }

    @inlinable
    public static func wrappingRem(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        if rhs == 0 {
            try Panics.raise("attempt to calculate the remainder with a divisor of zero", at: location)
        }
        return lhs.remainderReportingOverflow(dividingBy: rhs).partialValue
    }

    @inlinable
    public static func wrappingPow(_ base: T, _ exponent: UInt32) -> T {
        if exponent == 0 { return 1 }
        var base = base
        var exponent = exponent
        var accumulated: T = 1
        while true {
            if exponent & 1 == 1 {
                accumulated = accumulated &* base
                if exponent == 1 { return accumulated }
            }
            exponent /= 2
            base = base &* base
        }
    }

    @inlinable
    public static func saturatingAdd(_ lhs: T, _ rhs: T) -> T {
        let (value, overflow) = lhs.addingReportingOverflow(rhs)
        if !overflow { return value }
        return rhs > 0 ? T.max : T.min
    }

    @inlinable
    public static func saturatingSub(_ lhs: T, _ rhs: T) -> T {
        let (value, overflow) = lhs.subtractingReportingOverflow(rhs)
        if !overflow { return value }
        return rhs > 0 ? T.min : T.max
    }

    @inlinable
    public static func saturatingMul(_ lhs: T, _ rhs: T) -> T {
        let (value, overflow) = lhs.multipliedReportingOverflow(by: rhs)
        if !overflow { return value }
        return (lhs < 0) != (rhs < 0) ? T.min : T.max
    }

    /// `/` that gives the largest value for the one quotient that overflows.
    @inlinable
    public static func saturatingDiv(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        if rhs == 0 { try Panics.raise("attempt to divide by zero", at: location) }
        let (value, overflow) = lhs.dividedReportingOverflow(by: rhs)
        return overflow ? T.max : value
    }

    @inlinable
    public static func saturatingPow(_ base: T, _ exponent: UInt32) -> T {
        if let value = checkedPow(base, exponent) { return value }
        return base < 0 && exponent % 2 == 1 ? T.min : T.max
    }

    @inlinable
    public static func overflowingAdd(_ lhs: T, _ rhs: T) -> (T, Swift.Bool) {
        let (value, overflow) = lhs.addingReportingOverflow(rhs)
        return (value, overflow)
    }

    @inlinable
    public static func overflowingSub(_ lhs: T, _ rhs: T) -> (T, Swift.Bool) {
        let (value, overflow) = lhs.subtractingReportingOverflow(rhs)
        return (value, overflow)
    }

    @inlinable
    public static func overflowingMul(_ lhs: T, _ rhs: T) -> (T, Swift.Bool) {
        let (value, overflow) = lhs.multipliedReportingOverflow(by: rhs)
        return (value, overflow)
    }

    @inlinable
    public static func overflowingDiv(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> (T, Swift.Bool) {
        if rhs == 0 { try Panics.raise("attempt to divide by zero", at: location) }
        let (value, overflow) = lhs.dividedReportingOverflow(by: rhs)
        return (value, overflow)
    }

    @inlinable
    public static func overflowingRem(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> (T, Swift.Bool) {
        if rhs == 0 {
            try Panics.raise("attempt to calculate the remainder with a divisor of zero", at: location)
        }
        let (value, overflow) = lhs.remainderReportingOverflow(dividingBy: rhs)
        return (value, overflow)
    }

    @inlinable
    public static func overflowingNeg(_ operand: T) -> (T, Swift.Bool) {
        let (value, overflow) = T.zero.subtractingReportingOverflow(operand)
        return (value, overflow)
    }

    /// The shift taken modulo the width, and whether it was the width or more.
    @inlinable
    public static func overflowingShl(_ lhs: T, _ rhs: UInt32) -> (T, Swift.Bool) {
        (wrappingShl(lhs, rhs), rhs >= T.bitWidth)
    }

    @inlinable
    public static func overflowingShr(_ lhs: T, _ rhs: UInt32) -> (T, Swift.Bool) {
        (wrappingShr(lhs, rhs), rhs >= T.bitWidth)
    }

    /// As Rust's: whether any product it took overflowed, and none it did not need is taken.
    @inlinable
    public static func overflowingPow(_ base: T, _ exponent: UInt32) -> (T, Swift.Bool) {
        if exponent == 0 { return (1, false) }
        var base = base
        var exponent = exponent
        var accumulated: T = 1
        var overflowed = false
        while true {
            if exponent & 1 == 1 {
                let (product, overflow) = accumulated.multipliedReportingOverflow(by: base)
                if exponent == 1 { return (product, overflowed || overflow) }
                accumulated = product
                overflowed = overflowed || overflow
            }
            exponent /= 2
            let (square, overflow) = base.multipliedReportingOverflow(by: base)
            base = square
            overflowed = overflowed || overflow
        }
    }
}
