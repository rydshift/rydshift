/// What every integer type of Rust does, for each width: `Integer<Swift.Int32>` is `i32`.
public enum Integer<T: FixedWidthInteger> {
    /// The first item of the range `start..end`: none where it is empty.
    @inlinable
    public static func rangeStart(_ start: T, _ end: T) -> T? {
        start < end ? start : nil
    }

    /// The item after `item` of a range that ends at `end`, which `item` is below, so the
    /// step cannot overflow.
    @inlinable
    public static func rangeNext(_ item: T, _ end: T) -> T? {
        let next = item &+ 1
        return next < end ? next : nil
    }

    /// `+` with overflow checks.
    @inlinable
    public static func add(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        let (value, overflow) = lhs.addingReportingOverflow(rhs)
        if overflow { try Panics.raise("attempt to add with overflow", at: location) }
        return value
    }

    /// `-` with overflow checks.
    @inlinable
    public static func sub(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        let (value, overflow) = lhs.subtractingReportingOverflow(rhs)
        if overflow { try Panics.raise("attempt to subtract with overflow", at: location) }
        return value
    }

    /// `*` with overflow checks.
    @inlinable
    public static func mul(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        let (value, overflow) = lhs.multipliedReportingOverflow(by: rhs)
        if overflow { try Panics.raise("attempt to multiply with overflow", at: location) }
        return value
    }

    /// `/`, which panics on a zero divisor, and on the one quotient that overflows, whatever
    /// the build checks.
    @inlinable
    public static func div(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        if rhs == 0 { try Panics.raise("attempt to divide by zero", at: location) }
        let (value, overflow) = lhs.dividedReportingOverflow(by: rhs)
        if overflow { try Panics.raise("attempt to divide with overflow", at: location) }
        return value
    }

    /// `%`, which panics as `/` does.
    @inlinable
    public static func rem(_ lhs: T, _ rhs: T, at location: Location) throws(Panic) -> T {
        if rhs == 0 {
            try Panics.raise("attempt to calculate the remainder with a divisor of zero", at: location)
        }
        let (value, overflow) = lhs.remainderReportingOverflow(dividingBy: rhs)
        if overflow { try Panics.raise("attempt to calculate the remainder with overflow", at: location) }
        return value
    }

    /// Unary `-` with overflow checks.
    @inlinable
    public static func neg(_ operand: T, at location: Location) throws(Panic) -> T {
        let (value, overflow) = T.zero.subtractingReportingOverflow(operand)
        if overflow { try Panics.raise("attempt to negate with overflow", at: location) }
        return value
    }

    /// `<<` with overflow checks: a shift by the width or more, or by less than nothing.
    @inlinable
    public static func shl<R: BinaryInteger>(_ lhs: T, _ rhs: R, at location: Location) throws(Panic) -> T {
        if rhs < 0 || rhs >= T.bitWidth { try Panics.raise("attempt to shift left with overflow", at: location) }
        return lhs << rhs
    }

    /// `>>` with overflow checks.
    @inlinable
    public static func shr<R: BinaryInteger>(_ lhs: T, _ rhs: R, at location: Location) throws(Panic) -> T {
        if rhs < 0 || rhs >= T.bitWidth { try Panics.raise("attempt to shift right with overflow", at: location) }
        return lhs >> rhs
    }

    /// `<<` that wraps: the shift is taken modulo the width, as Rust's does without checks.
    @inlinable
    public static func wrappingShl<R: BinaryInteger>(_ lhs: T, _ rhs: R) -> T {
        lhs &<< T(truncatingIfNeeded: rhs)
    }

    /// `>>` that wraps.
    @inlinable
    public static func wrappingShr<R: BinaryInteger>(_ lhs: T, _ rhs: R) -> T {
        lhs &>> T(truncatingIfNeeded: rhs)
    }

    /// `Clone` of an integer, which is its value.
    public typealias Clone = Copied<T>

    /// `PartialEq` of an integer.
    public typealias PartialEq = Primitive<T>

    /// `PartialOrd` and `Ord` of an integer.
    public typealias PartialOrd = Ordered<T>
    public enum Ord: OrdWitness {
        public typealias Value = T
        public typealias Comparing = Ordered<T>

        public static func cmp(_ value: T, _ other: T) throws(Panic) -> Ordering {
            Ordering.of(value, other)
        }

        /// An integer's own `clamp`, which panics where it is called, naming its bounds.
        public static func clamp(
            _ value: T, _ low: T, _ high: T, at location: Location
        ) throws(Panic) -> T {
            if low > high {
                try Panics.raise(boundsReversed(low, high, Integer.Debug.self), at: location)
            }
            if value < low { return low }
            if value > high { return high }
            return value
        }

        public static func clampDropping<Glue: DropGlue>(
            _ value: T, _ low: T, _ high: T, _ dropValue: Glue.Type,
            at location: Location
        ) throws(Panic) -> T where Glue.Value == T {
            try defaultClampDropping(value, low, high, dropValue, at: location)
        }
    }
    public typealias Copy = Copied<T>

    /// The digits of `value` in `radix`, of its bits as an unsigned number of its width: how
    /// `{:x}`, `{:o}` and `{:b}` write a negative number.
    static func digits(_ value: T, radix: Int, uppercase: Bool) -> [UInt8] {
        Array(
            Swift.String(T.Magnitude(truncatingIfNeeded: value), radix: radix, uppercase: uppercase)
                .utf8)
    }

    public enum Display: DisplayWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.padIntegral(
                value.signum() >= 0, [], Array(Swift.String(value.magnitude).utf8))
        }

        /// Rust's: an unsigned integer is its digits made a string; a signed one is written into
        /// a string with room for the most digits its type has, and a sign where it is negative.
        public static func _toString(_ value: T) throws(Panic) -> RustString {
            let digits = Array(Swift.String(value.magnitude).utf8)
            guard T.isSigned else { return RustString(bytes: digits, cap: Swift.UInt(digits.count)) }
            let room = Swift.UInt(Swift.String(T.max).utf8.count)
            if value < 0 { return RustString(bytes: [UInt8(ascii: "-")] + digits, cap: room + 1) }
            return RustString(bytes: digits, cap: room)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch formatter.debugHex {
            case .lower: return try LowerHex.fmt(value, formatter)
            case .upper: return try UpperHex.fmt(value, formatter)
            case nil: return try Display.fmt(value, formatter)
            }
        }
    }

    public enum LowerHex: LowerHexWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.padIntegral(
                true, Array("0x".utf8), digits(value, radix: 16, uppercase: false))
        }
    }

    public enum UpperHex: UpperHexWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.padIntegral(
                true, Array("0x".utf8), digits(value, radix: 16, uppercase: true))
        }
    }

    public enum Octal: OctalWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.padIntegral(
                true, Array("0o".utf8), digits(value, radix: 8, uppercase: false))
        }
    }

    public enum Binary: BinaryWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.padIntegral(
                true, Array("0b".utf8), digits(value, radix: 2, uppercase: false))
        }
    }
}

extension Integer {
    /// `+` of an integer's `Sum`, which overflows where Rust's `Sum` of the type does.
    public static func sumAdd(_ lhs: T, _ rhs: T) throws(Panic) -> T {
        try add(lhs, rhs, at: IntegerPanicLocations.sum(T.self))
    }

    /// `*` of an integer's `Product`, which overflows where Rust's `Product` of the type does.
    public static func productMul(_ lhs: T, _ rhs: T) throws(Panic) -> T {
        guard let location = IntegerPanicLocations.product(T.self) else {
            IntegerPanicLocations.unsupported(T.self)
        }
        return try mul(lhs, rhs, at: location)
    }

    /// `+` that wraps, as an integer's `Sum` adds in a build without overflow checks.
    @inlinable
    public static func wrappingAdd(_ lhs: T, _ rhs: T) -> T {
        lhs &+ rhs
    }

    /// `*` that wraps.
    @inlinable
    public static func wrappingMul(_ lhs: T, _ rhs: T) -> T {
        lhs &* rhs
    }
}

extension Integer {
    /// `bool as T`: one for true, zero for false.
    @inlinable
    public static func of(_ value: Swift.Bool) -> T {
        value ? 1 : 0
    }

    public enum Default: DefaultWitness {
        public typealias Value = T

        @inlinable
        public static func `default`() throws(Panic) -> T { 0 }
    }
}
