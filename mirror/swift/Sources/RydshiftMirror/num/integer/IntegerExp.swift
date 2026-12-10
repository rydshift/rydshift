extension Integer {
    /// `LowerExp` of an integer: its digits as a coefficient below ten and a power of ten.
    public enum LowerExp: LowerExpWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try exponent(value, formatter, 0x65)
        }
    }

    /// `UpperExp` of an integer: as `LowerExp`, with a capital `E`.
    public enum UpperExp: UpperExpWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try exponent(value, formatter, 0x45)
        }
    }

    /// Rust's `exp_u64` and `exp_u128` (`core::fmt::num`): trailing zeros dropped without a
    /// precision, and a precision met by zeros or by rounding half to even.
    static func exponent(_ value: Number, _ formatter: Formatter, _ letter: UInt8) throws(Panic)
        -> FmtResult
    {
        let magnitude = value.magnitude
        var power = decimalLog(magnitude)
        var fraction = power
        var coefficient = magnitude
        var zeros = 0
        switch formatter.precision {
        case .none:
            while fraction != 0 && coefficient % 10 == 0 {
                coefficient /= 10
                fraction -= 1
            }
        case .some(let precision) where precision >= fraction:
            zeros = precision - fraction
        case .some(let precision):
            // Fewer digits than the value has: `fraction - precision` of them go, rounded half
            // to even, and a carry to ten moves the point.
            var scale: Number.Magnitude = 1
            for _ in 0..<(fraction - precision) { scale *= 10 }
            let floor = coefficient / scale
            let over = coefficient % scale
            let half = scale / 2
            let roundUp: Number.Magnitude = over < half ? 0 : over > half ? 1 : floor & 1
            coefficient = floor + roundUp
            fraction = precision
            if roundUp != 0 && decimalLog(coefficient) > fraction {
                coefficient /= 10
                power += 1
            }
        }
        let digits = Array(Swift.String(coefficient).utf8)
        var mantissa: [UInt8] = [digits[0]]
        if fraction != 0 || zeros != 0 {
            mantissa.append(0x2E)
            // The coefficient keeps `fraction` digits after its first, its own zeros included.
            let shown = digits.count - 1
            mantissa += [UInt8](repeating: 0x30, count: fraction - shown) + digits[1...]
        }
        let scaled = [letter] + Array(Swift.String(power).utf8)
        if zeros == 0 {
            return try formatter.padIntegral(value.signum() >= 0, [], mantissa + scaled)
        }
        let sign: [UInt8] =
            value.signum() < 0 ? [0x2D] : formatter.signPlus ? [0x2B] : []
        return try formatter.padFormatted(
            FormattedParts(sign: sign, parts: [.text(mantissa), .zeros(zeros), .text(scaled)]))
    }

    /// `checked_ilog10().unwrap_or(0)`: how many digits after the first `value` has.
    static func decimalLog(_ value: Number.Magnitude) -> Int {
        var remaining = value
        var log = 0
        while remaining >= 10 {
            remaining /= 10
            log += 1
        }
        return log
    }
}
