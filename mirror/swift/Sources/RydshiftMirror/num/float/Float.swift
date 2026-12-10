/// The standard library's impls for `f32` and `f64`, which Swift holds as `Float` and `Double`.
public enum Floating<Number: BinaryFloatingPoint & LosslessStringConvertible> {
    public typealias Clone = Copied<Number>
    public typealias Copy = Copied<Number>
    public typealias PartialEq = Primitive<Number>

    // Rust's comparison operators of floats, as functions: what the program's constants decide of
    // a comparison, a NaN's, Swift warns of where it sees the operator itself.
    @inlinable public static func lt(_ value: Number, _ other: Number) -> Swift.Bool { value < other }
    @inlinable public static func le(_ value: Number, _ other: Number) -> Swift.Bool { value <= other }
    @inlinable public static func gt(_ value: Number, _ other: Number) -> Swift.Bool { value > other }
    @inlinable public static func ge(_ value: Number, _ other: Number) -> Swift.Bool { value >= other }
    @inlinable public static func eq(_ value: Number, _ other: Number) -> Swift.Bool { value == other }
    @inlinable public static func ne(_ value: Number, _ other: Number) -> Swift.Bool { value != other }

    /// `PartialOrd`: unordered where either is NaN.
    public enum PartialOrd: PartialOrdWitness {
        public typealias Value = Number
        public typealias Other = Number

        @inlinable
        public static func partialCmp(_ value: Number, _ other: Number, at location: Location) throws(Panic) -> Ordering? {
            if value < other { return .Less }
            if value > other { return .Greater }
            return value == other ? .Equal : nil
        }

        @inlinable
        public static func lt(_ value: Number, _ other: Number, at location: Location) throws(Panic) -> Swift.Bool { value < other }

        @inlinable
        public static func le(_ value: Number, _ other: Number, at location: Location) throws(Panic) -> Swift.Bool { value <= other }

        @inlinable
        public static func gt(_ value: Number, _ other: Number, at location: Location) throws(Panic) -> Swift.Bool { value > other }

        @inlinable
        public static func ge(_ value: Number, _ other: Number, at location: Location) throws(Panic) -> Swift.Bool { value >= other }

        @inlinable
        public static func chainingLess(_ value: Number, _ other: Number) throws(Panic) -> Swift.Bool? {
            value == other ? nil : value < other
        }

        @inlinable
        public static func chainingGreater(_ value: Number, _ other: Number) throws(Panic) -> Swift.Bool? {
            value == other ? nil : value > other
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .display)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .debug)
        }
    }

    public enum LowerExp: LowerExpWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .lowerExponent)
        }
    }

    public enum UpperExp: UpperExpWitness {
        public typealias Value = Number

        public static func fmt(_ value: Number, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .upperExponent)
        }
    }

    /// How a float is written.
    enum Style {
        /// `Display`: a decimal, with no exponent and no fraction where it is whole.
        case display
        /// `Debug`: a decimal with a fraction, or an exponent where it is very large or small.
        case debug
        case lowerExponent
        case upperExponent
    }

    /// `value` written as `style` asks, with the formatter's precision and padding, in the parts
    /// `flt2dec` renders it in.
    static func written(_ value: Number, _ formatter: Formatter, _ style: Style) throws(Panic)
        -> FmtResult
    {
        // A NaN shows no sign, whatever the formatter asks for.
        if value.isNaN { return try formatter.padFormatted(FormattedParts(sign: [], parts: [.text(Array("NaN".utf8))])) }
        let sign: [UInt8] = value.sign == .minus ? [0x2D] : formatter.signPlus ? [0x2B] : []
        if value.isInfinite {
            return try formatter.padFormatted(FormattedParts(sign: sign, parts: [.text(Array("inf".utf8))]))
        }
        return try formatter.padFormatted(FormattedParts(sign: sign, parts: parts(value, formatter.precision, style)))
    }

    /// The parts of a finite `value`'s magnitude as `style` writes it, to `precision` digits after
    /// the point where it is given.
    static func parts(_ value: Number, _ precision: Int?, _ style: Style) -> [FormattedPart] {
        let ascii = FormattedParts.ascii
        switch style {
        case .display, .debug:
            if let precision {
                // `to_exact_fixed_str`: the digits up to the precision, as many as an exact
                // rendering of the float has, zeros after them.
                let exact = exact(value)
                let rounded = exact.rounded(keeping: exact.point + precision)
                if rounded.digits.isEmpty { return FormattedParts.zeroDecimal(precision) }
                let count = Swift.min(FormattedParts.maxDigits(decodedExponent(value)), rounded.point + precision)
                let digits = rounded.digits + [UInt8](repeating: 0, count: Swift.max(count - rounded.digits.count, 0))
                return FormattedParts.decimal(ascii(digits), rounded.point, precision)
            }
            let least = style == .display ? 0 : 1
            let shown = shortest(value)
            if shown.digits.isEmpty { return FormattedParts.zeroDecimal(least) }
            let magnitude = value.magnitude
            let large: Number = 1e16
            let small: Number = 1e-4
            if style == .debug && (magnitude >= large || magnitude < small) {
                return FormattedParts.exponent(ascii(shown.digits), shown.point, 0, 0x65)
            }
            return FormattedParts.decimal(ascii(shown.digits), shown.point, least)
        case .lowerExponent, .upperExponent:
            let letter: UInt8 = style == .lowerExponent ? 0x65 : 0x45
            if let precision {
                // `to_exact_exp_str`: as many digits as asked for, zeros after the float's own.
                let rounded = exact(value).rounded(keeping: precision + 1)
                if rounded.digits.isEmpty { return FormattedParts.zeroExponent(precision + 1, letter) }
                let digits = rounded.digits + [UInt8](repeating: 0, count: precision + 1 - rounded.digits.count)
                return FormattedParts.exponent(ascii(digits), rounded.point, precision + 1, letter)
            }
            let shown = shortest(value)
            if shown.digits.isEmpty { return [.text([0x30, letter, 0x30])] }
            return FormattedParts.exponent(ascii(shown.digits), shown.point, 0, letter)
        }
    }

    /// The binary exponent `flt2dec::decode` gives a finite, nonzero `value`: the integer
    /// exponent of a subnormal one; of a normal one, one less for its halfway neighbours, or two
    /// less where its mantissa is the smallest normal one's, as every power of two's is.
    static func decodedExponent(_ value: Number) -> Int {
        let bits = Number.significandBitCount
        let bias = (1 << (Number.exponentBitCount - 1)) - 1
        let field = Int(value.magnitude.exponentBitPattern)
        if field == 0 { return -(bias + bits) }
        return field - bias - bits - (value.magnitude.significandBitPattern == 0 ? 2 : 1)
    }

    /// The exact value of `value`'s magnitude, which is finite.
    static func exact(_ value: Number) -> Decimal {
        let magnitude = value.magnitude
        let fraction = UInt64(magnitude.significandBitPattern)
        let bits = Number.significandBitCount
        let bias = (1 << (Number.exponentBitCount - 1)) - 1
        let exponent = Int(magnitude.exponentBitPattern)
        if exponent == 0 { return Decimal.exact(fraction, 1 - bias - bits) }
        return Decimal.exact(fraction | (UInt64(1) << bits), exponent - bias - bits)
    }

    /// The fewest digits that read back as `value`'s magnitude, the nearest it of those, and of
    /// two as near, the one further from zero, as Rust's are; Swift's keeps the even one.
    static func shortest(_ value: Number) -> Decimal {
        let magnitude = value.magnitude
        let swift = parsed(Array(magnitude.description.utf8))
        guard !swift.digits.isEmpty else { return swift }
        var up = swift.digits
        var index = up.count - 1
        while index >= 0 && up[index] == 9 {
            up[index] = 0
            index -= 1
        }
        let carried = index < 0
        if carried { up.insert(1, at: 0) } else { up[index] += 1 }
        let candidate = Decimal(trimming: up, point: swift.point + (carried ? 1 : 0))
        let halfway = Decimal(trimming: swift.digits + [5], point: swift.point)
        guard let read = Number(text(candidate)), read == magnitude, exact(value) == halfway else {
            return swift
        }
        return candidate
    }

    /// What Swift's `description` writes of a finite magnitude, as a decimal.
    static func parsed(_ text: [UInt8]) -> Decimal {
        var digits: [UInt8] = []
        var point: Int?
        var exponent = 0
        var index = 0
        while index < text.count && text[index] != 0x65 {
            if text[index] == 0x2E { point = digits.count } else { digits.append(text[index] - 0x30) }
            index += 1
        }
        if index < text.count {
            index += 1
            var negative = false
            if text[index] == 0x2D || text[index] == 0x2B {
                negative = text[index] == 0x2D
                index += 1
            }
            while index < text.count {
                exponent = exponent * 10 + Int(text[index] - 0x30)
                index += 1
            }
            if negative { exponent = -exponent }
        }
        return Decimal(trimming: digits, point: (point ?? digits.count) + exponent)
    }

    /// `decimal` as text Swift reads back: `0.digits` × 10^point.
    static func text(_ decimal: Decimal) -> String {
        let digits = String(decoding: decimal.digits.map { digit in digit + 0x30 }, as: UTF8.self)
        return "0.\(digits)e\(decimal.point)"
    }
}


extension Floating {
    /// Where a float's `Sum` starts: negative zero, which adding any value leaves that value.
    public static var sumIdentity: Number { -Number.zero }

    @inlinable
    public static func add(_ lhs: Number, _ rhs: Number) throws(Panic) -> Number {
        lhs + rhs
    }

    @inlinable
    public static func mul(_ lhs: Number, _ rhs: Number) throws(Panic) -> Number {
        lhs * rhs
    }
}

extension Floating {
    /// `value as I`, as Rust casts a float to an integer: toward zero, saturated at the
    /// integer's bounds, and zero for NaN.
    @inlinable
    public static func saturated<Integral: FixedWidthInteger>(_ value: Number, _ integer: Integral.Type) -> Integral {
        if value.isNaN { return 0 }
        // The bounds are powers of two, or one less, whose float is the power of two: a value
        // at or past it is past every integer below it.
        if value >= Number(Integral.max) { return Integral.max }
        if value <= Number(Integral.min) { return Integral.min }
        return Integral(value)
    }

    public enum Default: DefaultWitness {
        public typealias Value = Number

        @inlinable
        public static func `default`() throws(Panic) -> Number { 0 }
    }
}
