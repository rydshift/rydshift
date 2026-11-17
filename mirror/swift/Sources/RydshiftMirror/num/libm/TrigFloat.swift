/// libm's sine, cosine and tangent of an `f32`, computed in doubles (`sinf.rs`, `cosf.rs`,
/// `tanf.rs`, `sincosf.rs` and their kernels and reduction).
extension Libm {
    private static let halfPi = Double.pi / 2
    private static let piOver2Head = 1.57079631090164184570e+00
    private static let piOver2Tail = 1.58932547735281966916e-08

    static func kSinf(_ value: Double) -> Float {
        let square = value * value
        let fourth = square * square
        let series = -0.000198393348360966317347 + square * 0.0000027183114939898219064
        let cube = square * value
        return Float((value + cube * (-0.166666666416265235595 + square * 0.0083333293858894631756)) + cube * fourth * series)
    }

    static func kCosf(_ value: Double) -> Float {
        let square = value * value
        let fourth = square * square
        let series = -0.00138867637746099294692 + square * 0.0000243904487962774090654
        return Float(((1.0 + square * -0.499999997251031003120) + fourth * 0.0416666233237390631894) + (fourth * square) * series)
    }

    static func kTanf(_ value: Double, _ odd: Bool) -> Float {
        let square = value * value
        var series = 0.00297435743359967304927 + square * 0.00946564784943673166728
        let middle = 0.0533812378445670393523 + square * 0.0245283181166547278873
        let fourth = square * square
        let cube = square * value
        let low = 0.333331395030791399758 + square * 0.133392002712976742718
        series = (value + cube * low) + (cube * fourth) * (middle + fourth * series)
        return Float(odd ? -1.0 / series : series)
    }

    static func remPio2f(_ value: Float) -> (Int32, Double) {
        let wide = Double(value)
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude < 0x4dc9_0fdb {
            let toInt = 1.5 / Double.ulpOfOne
            let rounded = wide * 6.36619772367581382433e-01 + toInt
            let multiple = rounded - toInt
            return (int32(multiple), wide - multiple * piOver2Head - multiple * piOver2Tail)
        }
        if magnitude >= 0x7f80_0000 { return (0, wide - wide) }
        let negative = value.bitPattern >> 31 != 0
        let exponent = Int32(magnitude >> 23) - (0x7f + 23)
        let scaled = Double(Float(bitPattern: magnitude &- (UInt32(bitPattern: exponent) << 23)))
        let (quadrant, reduced) = remPio2Large([scaled], exponent, .single)
        if negative { return (-quadrant, -reduced[0]) }
        return (quadrant, reduced[0])
    }

    static func sinf(_ value: Float) -> Float {
        let wide = Double(value)
        let negative = value.bitPattern >> 31 != 0
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude <= 0x3f49_0fda {
            if magnitude < 0x3980_0000 { return value }
            return kSinf(wide)
        }
        if magnitude <= 0x407b_53d1 {
            if magnitude <= 0x4016_cbe3 {
                return negative ? -kCosf(wide + halfPi) : kCosf(wide - halfPi)
            }
            return kSinf(negative ? -(wide + 2 * halfPi) : -(wide - 2 * halfPi))
        }
        if magnitude <= 0x40e2_31d5 {
            if magnitude <= 0x40af_eddf {
                return negative ? kCosf(wide + 3 * halfPi) : -kCosf(wide - 3 * halfPi)
            }
            return kSinf(negative ? wide + 4 * halfPi : wide - 4 * halfPi)
        }
        if magnitude >= 0x7f80_0000 { return value - value }
        let (quadrant, reduced) = remPio2f(value)
        switch quadrant & 3 {
        case 0: return kSinf(reduced)
        case 1: return kCosf(reduced)
        case 2: return kSinf(-reduced)
        default: return -kCosf(reduced)
        }
    }

    static func cosf(_ value: Float) -> Float {
        let wide = Double(value)
        let negative = value.bitPattern >> 31 != 0
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude <= 0x3f49_0fda {
            if magnitude < 0x3980_0000 { return 1 }
            return kCosf(wide)
        }
        if magnitude <= 0x407b_53d1 {
            if magnitude > 0x4016_cbe3 {
                return -kCosf(negative ? wide + 2 * halfPi : wide - 2 * halfPi)
            }
            return negative ? kSinf(wide + halfPi) : kSinf(halfPi - wide)
        }
        if magnitude <= 0x40e2_31d5 {
            if magnitude > 0x40af_eddf {
                return kCosf(negative ? wide + 4 * halfPi : wide - 4 * halfPi)
            }
            return negative ? kSinf(-wide - 3 * halfPi) : kSinf(wide - 3 * halfPi)
        }
        if magnitude >= 0x7f80_0000 { return value - value }
        let (quadrant, reduced) = remPio2f(value)
        switch quadrant & 3 {
        case 0: return kCosf(reduced)
        case 1: return kSinf(-reduced)
        case 2: return -kCosf(reduced)
        default: return kSinf(reduced)
        }
    }

    static func tanf(_ value: Float) -> Float {
        let wide = Double(value)
        let negative = value.bitPattern >> 31 != 0
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude <= 0x3f49_0fda {
            if magnitude < 0x3980_0000 { return value }
            return kTanf(wide, false)
        }
        if magnitude <= 0x407b_53d1 {
            if magnitude <= 0x4016_cbe3 {
                return kTanf(negative ? wide + halfPi : wide - halfPi, true)
            }
            return kTanf(negative ? wide + 2 * halfPi : wide - 2 * halfPi, false)
        }
        if magnitude <= 0x40e2_31d5 {
            if magnitude <= 0x40af_eddf {
                return kTanf(negative ? wide + 3 * halfPi : wide - 3 * halfPi, true)
            }
            return kTanf(negative ? wide + 4 * halfPi : wide - 4 * halfPi, false)
        }
        if magnitude >= 0x7f80_0000 { return value - value }
        let (quadrant, reduced) = remPio2f(value)
        return kTanf(reduced, quadrant & 1 != 0)
    }

    static func sincosf(_ value: Float) -> (Float, Float) {
        let wide = Double(value)
        let negative = value.bitPattern >> 31 != 0
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude <= 0x3f49_0fda {
            if magnitude < 0x3980_0000 { return (value, 1) }
            return (kSinf(wide), kCosf(wide))
        }
        if magnitude <= 0x407b_53d1 {
            if magnitude <= 0x4016_cbe3 {
                if negative { return (-kCosf(wide + halfPi), kSinf(wide + halfPi)) }
                return (kCosf(halfPi - wide), kSinf(halfPi - wide))
            }
            if negative { return (-kSinf(wide + 2 * halfPi), -kCosf(wide + 2 * halfPi)) }
            return (-kSinf(wide - 2 * halfPi), -kCosf(wide - 2 * halfPi))
        }
        if magnitude <= 0x40e2_31d5 {
            if magnitude <= 0x40af_eddf {
                if negative { return (kCosf(wide + 3 * halfPi), -kSinf(wide + 3 * halfPi)) }
                return (-kCosf(wide - 3 * halfPi), kSinf(wide - 3 * halfPi))
            }
            if negative { return (kSinf(wide + 4 * halfPi), kCosf(wide + 4 * halfPi)) }
            return (kSinf(wide - 4 * halfPi), kCosf(wide - 4 * halfPi))
        }
        if magnitude >= 0x7f80_0000 {
            let nan = value - value
            return (nan, nan)
        }
        let (quadrant, reduced) = remPio2f(value)
        let sine = kSinf(reduced)
        let cosine = kCosf(reduced)
        switch quadrant & 3 {
        case 0: return (sine, cosine)
        case 1: return (cosine, -sine)
        case 2: return (-sine, -cosine)
        default: return (-cosine, sine)
        }
    }
}
