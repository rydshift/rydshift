/// libm's `asinh` and `acosh` of a double and of an `f32`.
extension Libm {
    private static let ln2 = Double(bitPattern: 0x3fe6_2e42_fefa_39ef)
    private static let ln2Float = Float(bitPattern: 0x3f31_7218)

    static func asinh(_ value: Double) -> Double {
        let exponent = (value.bitPattern >> 52) & 0x7ff
        let negative = value.bitPattern >> 63 != 0
        var magnitude = Double(bitPattern: value.bitPattern & (~UInt64(0) >> 1))
        if exponent >= 0x3ff + 26 {
            magnitude = log(magnitude) + ln2
        } else if exponent >= 0x3ff + 1 {
            magnitude = log(2.0 * magnitude + 1.0 / ((magnitude * magnitude + 1.0).squareRoot() + magnitude))
        } else if exponent >= 0x3ff - 26 {
            magnitude = log1p(magnitude + magnitude * magnitude / ((magnitude * magnitude + 1.0).squareRoot() + 1.0))
        }
        return negative ? -magnitude : magnitude
    }

    static func acosh(_ value: Double) -> Double {
        let bits = value.bitPattern
        if bits & ~(UInt64(1) << 63) < (2.0 as Double).bitPattern {
            let less = value - 1.0
            return log1p(less + (less * less + 2.0 * less).squareRoot())
        }
        if bits < Double(1 << 26).bitPattern {
            return log(2.0 * value - 1.0 / (value + (value * value - 1.0).squareRoot()))
        }
        return log(value) + ln2
    }

    static func asinhf(_ value: Float) -> Float {
        let bits = value.bitPattern & 0x7fff_ffff
        let negative = value.bitPattern >> 31 != 0
        var magnitude = Float(bitPattern: bits)
        if bits >= 0x3f80_0000 + (12 << 23) {
            magnitude = logf(magnitude) + ln2Float
        } else if bits >= 0x3f80_0000 + (1 << 23) {
            magnitude = logf(2 * magnitude + 1 / ((magnitude * magnitude + 1).squareRoot() + magnitude))
        } else if bits >= 0x3f80_0000 - (12 << 23) {
            magnitude = log1pf(magnitude + magnitude * magnitude / ((magnitude * magnitude + 1).squareRoot() + 1))
        }
        return negative ? -magnitude : magnitude
    }

    static func acoshf(_ value: Float) -> Float {
        let bits = value.bitPattern
        if bits & ~(UInt32(1) << 31) < (2.0 as Float).bitPattern {
            let less = value - 1
            return log1pf(less + (less * less + 2 * less).squareRoot())
        }
        if bits < Float(1 << 12).bitPattern {
            return logf(2 * value - 1 / (value + (value * value - 1).squareRoot()))
        }
        return logf(value) + ln2Float
    }
}
