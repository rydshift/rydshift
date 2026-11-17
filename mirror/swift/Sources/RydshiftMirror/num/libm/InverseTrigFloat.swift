/// libm's `asinf`, `acosf`, `atanf` and `atan2f`.
extension Libm {
    private static let pio2HighFloat: Float = 1.5707962513e+00
    private static let pio2LowFloat: Float = 7.5497894159e-08
    private static let atanHighFloat: [Float] = [4.6364760399e-01, 7.8539812565e-01, 9.8279368877e-01, 1.5707962513e+00]
    private static let atanLowFloat: [Float] = [5.0121582440e-09, 3.7748947079e-08, 3.4473217170e-08, 7.5497894159e-08]

    /// The rational approximation `asinf` and `acosf` share.
    private static func arcRatioFloat(_ square: Float) -> Float {
        let numerator = square * (1.6666586697e-01 + square * (-4.2743422091e-02 + square * -8.6563630030e-03))
        let denominator = 1 + square * -7.0662963390e-01
        return numerator / denominator
    }

    static func asinf(_ value: Float) -> Float {
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude >= 0x3f80_0000 {
            if magnitude == 0x3f80_0000 {
                return Float(Double(value) * 1.570796326794896558e+00 + Double(bitPattern: 0x3870_0000_0000_0000))
            }
            return 0 / (value - value)
        }
        if magnitude < 0x3f00_0000 {
            if magnitude >= 0x0080_0000 && magnitude < 0x3980_0000 { return value }
            return value + value * arcRatioFloat(value * value)
        }
        let square = (1 - value.magnitude) * 0.5
        let root = Double(square).squareRoot()
        let result = Float(1.570796326794896558e+00 - 2.0 * (root + root * Double(arcRatioFloat(square))))
        return value.bitPattern >> 31 != 0 ? -result : result
    }

    static func acosf(_ value: Float) -> Float {
        let tiny = Float(bitPattern: 0x0380_0000)
        let negative = value.bitPattern >> 31 != 0
        let magnitude = value.bitPattern & 0x7fff_ffff
        if magnitude >= 0x3f80_0000 {
            if magnitude == 0x3f80_0000 { return negative ? 2 * pio2HighFloat + tiny : 0 }
            return 0 / (value - value)
        }
        if magnitude < 0x3f00_0000 {
            if magnitude <= 0x3280_0000 { return pio2HighFloat + tiny }
            return pio2HighFloat - (value - (pio2LowFloat - value * arcRatioFloat(value * value)))
        }
        if negative {
            let square = (1 + value) * 0.5
            let root = square.squareRoot()
            let rest = arcRatioFloat(square) * root - pio2LowFloat
            return 2 * (pio2HighFloat - (root + rest))
        }
        let square = (1 - value) * 0.5
        let root = square.squareRoot()
        let rootHead = Float(bitPattern: root.bitPattern & 0xffff_f000)
        let correction = (square - rootHead * rootHead) / (root + rootHead)
        let rest = arcRatioFloat(square) * root + correction
        return 2 * (rootHead + rest)
    }

    static func atanf(_ value: Float) -> Float {
        var argument = value
        var magnitude = argument.bitPattern
        let negative = magnitude >> 31 != 0
        magnitude &= 0x7fff_ffff
        if magnitude >= 0x4c80_0000 {
            if argument.isNaN { return argument }
            let limit = atanHighFloat[3] + Float(bitPattern: 0x0380_0000)
            return negative ? -limit : limit
        }
        let segment: Int
        if magnitude < 0x3ee0_0000 {
            if magnitude < 0x3980_0000 { return argument }
            segment = -1
        } else {
            argument = argument.magnitude
            if magnitude < 0x3f98_0000 {
                if magnitude < 0x3f30_0000 {
                    argument = (2 * argument - 1) / (2 + argument)
                    segment = 0
                } else {
                    argument = (argument - 1) / (argument + 1)
                    segment = 1
                }
            } else if magnitude < 0x401c_0000 {
                argument = (argument - 1.5) / (1 + 1.5 * argument)
                segment = 2
            } else {
                argument = -1 / argument
                segment = 3
            }
        }
        let square = argument * argument
        let fourth = square * square
        let odd = square * (3.3333328366e-01 + fourth * (1.4253635705e-01 + fourth * 6.1687607318e-02))
        let even = fourth * (-1.9999158382e-01 + fourth * -1.0648017377e-01)
        if segment < 0 { return argument - argument * (odd + even) }
        let result = atanHighFloat[segment] - ((argument * (odd + even) - atanLowFloat[segment]) - argument)
        return negative ? -result : result
    }

    static func atan2f(_ numerator: Float, _ denominator: Float) -> Float {
        let pi: Float = 3.1415927410e+00
        let piLow: Float = -8.7422776573e-08
        if denominator.isNaN || numerator.isNaN { return denominator + numerator }
        var denominatorBits = denominator.bitPattern
        var numeratorBits = numerator.bitPattern
        if denominatorBits == 0x3f80_0000 { return atanf(numerator) }
        let signs = ((numeratorBits >> 31) & 1) | ((denominatorBits >> 30) & 2)
        denominatorBits &= 0x7fff_ffff
        numeratorBits &= 0x7fff_ffff
        if numeratorBits == 0 {
            switch signs {
            case 0, 1: return numerator
            case 2: return pi
            default: return -pi
            }
        }
        if denominatorBits == 0 { return signs & 1 != 0 ? -pi / 2 : pi / 2 }
        if denominatorBits == 0x7f80_0000 {
            if numeratorBits == 0x7f80_0000 {
                switch signs {
                case 0: return pi / 4
                case 1: return -pi / 4
                case 2: return 3 * pi / 4
                default: return -3 * pi / 4
                }
            }
            switch signs {
            case 0: return 0
            case 1: return -0.0
            case 2: return pi
            default: return -pi
            }
        }
        if denominatorBits + (26 << 23) < numeratorBits || numeratorBits == 0x7f80_0000 {
            return signs & 1 != 0 ? -pi / 2 : pi / 2
        }
        let angle =
            signs & 2 != 0 && numeratorBits + (26 << 23) < denominatorBits
            ? 0 : atanf((numerator / denominator).magnitude)
        switch signs {
        case 0: return angle
        case 1: return -angle
        case 2: return pi - (angle - piLow)
        default: return (angle - piLow) - pi
        }
    }
}
