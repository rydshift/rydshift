/// The standard library's impls for `f32` and `f64`, which Swift holds as `Float` and `Double`.
public enum Floating<T: BinaryFloatingPoint & LosslessStringConvertible> {
    public typealias Clone = Copied<T>
    public typealias Copy = Copied<T>
    public typealias PartialEq = Primitive<T>

    // Rust's comparison operators of floats, as functions: what the program's constants decide of
    // a comparison, a NaN's, Swift warns of where it sees the operator itself.
    @inlinable public static func lt(_ value: T, _ other: T) -> Swift.Bool { value < other }
    @inlinable public static func le(_ value: T, _ other: T) -> Swift.Bool { value <= other }
    @inlinable public static func gt(_ value: T, _ other: T) -> Swift.Bool { value > other }
    @inlinable public static func ge(_ value: T, _ other: T) -> Swift.Bool { value >= other }
    @inlinable public static func eq(_ value: T, _ other: T) -> Swift.Bool { value == other }
    @inlinable public static func ne(_ value: T, _ other: T) -> Swift.Bool { value != other }

    /// `PartialOrd`: unordered where either is NaN.
    public enum PartialOrd: PartialOrdWitness {
        public typealias Value = T
        public typealias Other = T

        @inlinable
        public static func partialCmp(_ value: T, _ other: T, at location: Location) throws(Panic) -> Ordering? {
            if value < other { return .Less }
            if value > other { return .Greater }
            return value == other ? .Equal : nil
        }

        @inlinable
        public static func lt(_ value: T, _ other: T, at location: Location) throws(Panic) -> Swift.Bool { value < other }

        @inlinable
        public static func le(_ value: T, _ other: T, at location: Location) throws(Panic) -> Swift.Bool { value <= other }

        @inlinable
        public static func gt(_ value: T, _ other: T, at location: Location) throws(Panic) -> Swift.Bool { value > other }

        @inlinable
        public static func ge(_ value: T, _ other: T, at location: Location) throws(Panic) -> Swift.Bool { value >= other }

        @inlinable
        public static func chainingLess(_ value: T, _ other: T) throws(Panic) -> Swift.Bool? {
            value == other ? nil : value < other
        }

        @inlinable
        public static func chainingGreater(_ value: T, _ other: T) throws(Panic) -> Swift.Bool? {
            value == other ? nil : value > other
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .display)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .debug)
        }
    }

    public enum LowerExp: LowerExpWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try written(value, formatter, .lowerExponent)
        }
    }

    public enum UpperExp: UpperExpWitness {
        public typealias Value = T

        public static func fmt(_ value: T, _ formatter: Formatter) throws(Panic) -> FmtResult {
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

    /// `value` written as `style` asks, with the formatter's precision and padding.
    static func written(_ value: T, _ formatter: Formatter, _ style: Style) throws(Panic)
        -> FmtResult
    {
        // A NaN shows no sign, whatever the formatter asks for.
        if value.isNaN { return try formatter.padNumeric([], Array("NaN".utf8)) }
        let sign: [UInt8] = value.sign == .minus ? [0x2D] : formatter.signPlus ? [0x2B] : []
        if value.isInfinite { return try formatter.padNumeric(sign, Array("inf".utf8)) }
        let body: [UInt8]
        switch style {
        case .display, .debug:
            if let precision = formatter.precision {
                let exact = exact(value)
                body = exact.rounded(keeping: exact.point + precision).fixed(precision)
            } else if style == .display {
                let shown = shortest(value)
                body = shown.fixed(Swift.max(shown.digits.count - shown.point, 0))
            } else {
                let magnitude = value.magnitude
                let large: T = 1e16
                let small: T = 1e-4
                if magnitude != 0 && (magnitude >= large || magnitude < small) {
                    body = scientific(shortest(value), [0x65])
                } else {
                    let shown = shortest(value)
                    body = shown.fixed(Swift.max(shown.digits.count - shown.point, 1))
                }
            }
        case .lowerExponent, .upperExponent:
            let letter: [UInt8] = style == .lowerExponent ? [0x65] : [0x45]
            if let precision = formatter.precision {
                let rounded = exact(value).rounded(keeping: precision + 1)
                var digits = (0..<(precision + 1)).map { position in rounded.digit(position) }
                if rounded.digits.isEmpty { digits = Array(repeating: 0, count: precision + 1) }
                let point = rounded.digits.isEmpty ? 1 : rounded.point
                body = mantissa(digits) + letter + Array(String(point - 1).utf8)
            } else {
                body = scientific(shortest(value), letter)
            }
        }
        return try formatter.padNumeric(sign, body)
    }

    /// `decimal` as a mantissa of one whole digit and an exponent after `letter`.
    static func scientific(_ decimal: Decimal, _ letter: [UInt8]) -> [UInt8] {
        if decimal.digits.isEmpty { return [0x30] + letter + [0x30] }
        return mantissa(decimal.digits) + letter + Array(String(decimal.point - 1).utf8)
    }

    /// `digits` with a point after the first.
    static func mantissa(_ digits: [UInt8]) -> [UInt8] {
        var text: [UInt8] = [(digits.first ?? 0) + 0x30]
        if digits.count > 1 {
            text.append(0x2E)
            text += digits.dropFirst().map { digit in digit + 0x30 }
        }
        return text
    }

    /// The exact value of `value`'s magnitude, which is finite.
    static func exact(_ value: T) -> Decimal {
        let magnitude = value.magnitude
        let fraction = UInt64(magnitude.significandBitPattern)
        let bits = T.significandBitCount
        let bias = (1 << (T.exponentBitCount - 1)) - 1
        let exponent = Int(magnitude.exponentBitPattern)
        if exponent == 0 { return Decimal.exact(fraction, 1 - bias - bits) }
        return Decimal.exact(fraction | (UInt64(1) << bits), exponent - bias - bits)
    }

    /// The fewest digits that read back as `value`'s magnitude, the nearest it of those, and of
    /// two as near, the one further from zero, as Rust's are; Swift's keeps the even one.
    static func shortest(_ value: T) -> Decimal {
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
        guard let read = T(text(candidate)), read == magnitude, exact(value) == halfway else {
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

extension Formatter {
    /// `Formatter::pad_formatted_parts`: `sign` then `body`, padded to the width, with zeros
    /// after the sign where the formatter pads with them.
    public func padNumeric(_ sign: [UInt8], _ body: [UInt8]) throws(Panic) -> FmtResult {
        let length = sign.count + body.count
        guard let width, length < width else { return try written(sign + body) }
        if zeroPad {
            return try written(sign + Array(repeating: 0x30, count: width - length) + body)
        }
        let after: Int
        switch try padding(width - length, .right) {
        case .ok(let count): after = count
        case .err(let error): return .err(error)
        }
        if case .err(let error) = try written(sign + body) { return .err(error) }
        return try fills(after)
    }
}

extension Floating {
    /// Where a float's `Sum` starts: negative zero, which adding any value leaves that value.
    public static var sumIdentity: T { -T.zero }

    @inlinable
    public static func add(_ lhs: T, _ rhs: T) throws(Panic) -> T {
        lhs + rhs
    }

    @inlinable
    public static func mul(_ lhs: T, _ rhs: T) throws(Panic) -> T {
        lhs * rhs
    }
}

extension Floating {
    /// `value as I`, as Rust casts a float to an integer: toward zero, saturated at the
    /// integer's bounds, and zero for NaN.
    @inlinable
    public static func saturated<I: FixedWidthInteger>(_ value: T, _ integer: I.Type) -> I {
        if value.isNaN { return 0 }
        // The bounds are powers of two, or one less, whose float is the power of two: a value
        // at or past it is past every integer below it.
        if value >= T(I.max) { return I.max }
        if value <= T(I.min) { return I.min }
        return I(value)
    }

    public enum Default: DefaultWitness {
        public typealias Value = T

        @inlinable
        public static func `default`() throws(Panic) -> T { 0 }
    }
}
