/// libm's `asin`, `acos`, `atan` and `atan2` of a double.
extension Libm {
    private static let pio2High = 1.57079632679489655800e+00
    private static let pio2Low = 6.12323399573676603587e-17
    private static let atanHigh: [Double] = [
        4.63647609000806093515e-01, 7.85398163397448278999e-01, 9.82793723247329054082e-01,
        1.57079632679489655800e+00,
    ]
    private static let atanLow: [Double] = [
        2.26987774529616870924e-17, 3.06161699786838301793e-17, 1.39033110312309984516e-17,
        6.12323399573676603587e-17,
    ]
    private static let atanCoefficients: [Double] = [
        3.33333333333329318027e-01, -1.99999999998764832476e-01, 1.42857142725034663711e-01,
        -1.11111104054623557880e-01, 9.09088713343650656196e-02, -7.69187620504482999495e-02,
        6.66107313738753120669e-02, -5.83357013379057348645e-02, 4.97687799461593236017e-02,
        -3.65315727442169155270e-02, 1.62858201153657823623e-02,
    ]

    /// The rational approximation `asin` and `acos` share.
    private static func arcRatio(_ square: Double) -> Double {
        let numerator =
            square * (1.66666666666666657415e-01 + square * (-3.25565818622400915405e-01 + square * (2.01212532134862925881e-01 + square * (-4.00555345006794114027e-02 + square * (7.91534994289814532176e-04 + square * 3.47933107596021167570e-05)))))
        let denominator =
            1.0 + square * (-2.40339491173441421878e+00 + square * (2.02094576023350569471e+00 + square * (-6.88283971605453293030e-01 + square * 7.70381505559019352791e-02)))
        return numerator / denominator
    }

    static func asin(_ value: Double) -> Double {
        let high = highWord(value)
        let magnitude = high & 0x7fff_ffff
        if magnitude >= 0x3ff0_0000 {
            if (magnitude &- 0x3ff0_0000) | lowWord(value) == 0 {
                return value * pio2High + Double(bitPattern: 0x3870_0000_0000_0000)
            }
            return 0.0 / (value - value)
        }
        if magnitude < 0x3fe0_0000 {
            if magnitude >= 0x0010_0000 && magnitude < 0x3e50_0000 { return value }
            return value + value * arcRatio(value * value)
        }
        let square = (1.0 - value.magnitude) * 0.5
        let root = square.squareRoot()
        let ratio = arcRatio(square)
        var result: Double
        if magnitude >= 0x3fef_3333 {
            result = pio2High - (2.0 * (root + root * ratio) - pio2Low)
        } else {
            let rootHead = zeroLowWord(root)
            let correction = (square - rootHead * rootHead) / (root + rootHead)
            result =
                0.5 * pio2High - (2.0 * root * ratio - (pio2Low - 2.0 * correction) - (0.5 * pio2High - 2.0 * rootHead))
        }
        return high >> 31 != 0 ? -result : result
    }

    static func acos(_ value: Double) -> Double {
        let tiny = Double(bitPattern: 0x3870_0000_0000_0000)
        let high = highWord(value)
        let magnitude = high & 0x7fff_ffff
        if magnitude >= 0x3ff0_0000 {
            if (magnitude &- 0x3ff0_0000) | lowWord(value) == 0 {
                if high >> 31 != 0 { return 2.0 * pio2High + tiny }
                return 0.0
            }
            return 0.0 / (value - value)
        }
        if magnitude < 0x3fe0_0000 {
            if magnitude <= 0x3c60_0000 { return pio2High + tiny }
            return pio2High - (value - (pio2Low - value * arcRatio(value * value)))
        }
        if high >> 31 != 0 {
            let square = (1.0 + value) * 0.5
            let root = square.squareRoot()
            let rest = arcRatio(square) * root - pio2Low
            return 2.0 * (pio2High - (root + rest))
        }
        let square = (1.0 - value) * 0.5
        let root = square.squareRoot()
        let rootHead = zeroLowWord(root)
        let correction = (square - rootHead * rootHead) / (root + rootHead)
        let rest = arcRatio(square) * root + correction
        return 2.0 * (rootHead + rest)
    }

    static func atan(_ value: Double) -> Double {
        let table = atanCoefficients
        var argument = value
        var magnitude = highWord(argument)
        let negative = magnitude >> 31 != 0
        magnitude &= 0x7fff_ffff
        if magnitude >= 0x4410_0000 {
            if argument.isNaN { return argument }
            let limit = atanHigh[3] + Double(bitPattern: 0x0380_0000)
            return negative ? -limit : limit
        }
        let segment: Int
        if magnitude < 0x3fdc_0000 {
            if magnitude < 0x3e40_0000 { return argument }
            segment = -1
        } else {
            argument = argument.magnitude
            if magnitude < 0x3ff3_0000 {
                if magnitude < 0x3fe6_0000 {
                    argument = (2.0 * argument - 1.0) / (2.0 + argument)
                    segment = 0
                } else {
                    argument = (argument - 1.0) / (argument + 1.0)
                    segment = 1
                }
            } else if magnitude < 0x4003_8000 {
                argument = (argument - 1.5) / (1.0 + 1.5 * argument)
                segment = 2
            } else {
                argument = -1.0 / argument
                segment = 3
            }
        }
        let square = argument * argument
        let fourth = square * square
        let odd =
            square * (table[0] + fourth * (table[2] + fourth * (table[4] + fourth * (table[6] + fourth * (table[8] + fourth * table[10])))))
        let even = fourth * (table[1] + fourth * (table[3] + fourth * (table[5] + fourth * (table[7] + fourth * table[9]))))
        if segment < 0 { return argument - argument * (odd + even) }
        let result = atanHigh[segment] - (argument * (odd + even) - atanLow[segment] - argument)
        return negative ? -result : result
    }

    static func atan2(_ numerator: Double, _ denominator: Double) -> Double {
        let pi = 3.1415926535897931160E+00
        let piLow = 1.2246467991473531772E-16
        if denominator.isNaN || numerator.isNaN { return denominator + numerator }
        var denominatorHigh = highWord(denominator)
        let denominatorLow = lowWord(denominator)
        var numeratorHigh = highWord(numerator)
        let numeratorLow = lowWord(numerator)
        if (denominatorHigh &- 0x3ff0_0000) | denominatorLow == 0 { return atan(numerator) }
        let signs = ((numeratorHigh >> 31) & 1) | ((denominatorHigh >> 30) & 2)
        denominatorHigh &= 0x7fff_ffff
        numeratorHigh &= 0x7fff_ffff
        if numeratorHigh | numeratorLow == 0 {
            switch signs {
            case 0, 1: return numerator
            case 2: return pi
            default: return -pi
            }
        }
        if denominatorHigh | denominatorLow == 0 { return signs & 1 != 0 ? -pi / 2.0 : pi / 2.0 }
        if denominatorHigh == 0x7ff0_0000 {
            if numeratorHigh == 0x7ff0_0000 {
                switch signs {
                case 0: return pi / 4.0
                case 1: return -pi / 4.0
                case 2: return 3.0 * pi / 4.0
                default: return -3.0 * pi / 4.0
                }
            }
            switch signs {
            case 0: return 0.0
            case 1: return -0.0
            case 2: return pi
            default: return -pi
            }
        }
        if denominatorHigh &+ (64 << 20) < numeratorHigh || numeratorHigh == 0x7ff0_0000 {
            return signs & 1 != 0 ? -pi / 2.0 : pi / 2.0
        }
        let angle =
            signs & 2 != 0 && numeratorHigh &+ (64 << 20) < denominatorHigh
            ? 0.0 : atan((numerator / denominator).magnitude)
        switch signs {
        case 0: return angle
        case 1: return -angle
        case 2: return pi - (angle - piLow)
        default: return (angle - piLow) - pi
        }
    }
}
