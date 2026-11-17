/// libm's `exp`, `exp2` and `expm1` of a double.
extension Libm {
    private static let ln2High = 6.93147180369123816490e-01
    private static let ln2Low = 1.90821492927058770002e-10
    private static let invLn2 = 1.44269504088896338700e+00
    private static let twoTo1023 = Double(bitPattern: 0x7fe0_0000_0000_0000)

    static func exp(_ value: Double) -> Double {
        var argument = value
        var high = highWord(argument)
        let sign = Int32(high >> 31)
        high &= 0x7fff_ffff
        if high >= 0x4086_232b {
            if argument.isNaN { return argument }
            if argument > 709.782712893383973096 { return argument * twoTo1023 }
            if argument < -708.39641853226410622 && argument < -745.13321910194110842 { return 0 }
        }
        let head: Double
        let tail: Double
        let multiple: Int32
        if high > 0x3fd6_2e42 {
            if high >= 0x3ff0_a2b2 {
                multiple = int32(invLn2 * argument + (sign == 0 ? 0.5 : -0.5))
            } else {
                multiple = 1 - sign - sign
            }
            head = argument - Double(multiple) * ln2High
            tail = Double(multiple) * ln2Low
            argument = head - tail
        } else if high > 0x3e30_0000 {
            multiple = 0
            head = argument
            tail = 0
        } else {
            return 1 + argument
        }
        let square = argument * argument
        let correction =
            argument - square * (1.66666666666666019037e-01 + square * (-2.77777777770155933842e-03 + square * (6.61375632143793436117e-05 + square * (-1.65339022054652515390e-06 + square * 4.13813679705723846039e-08))))
        let result = 1 + (argument * correction / (2 - correction) - tail + head)
        return multiple == 0 ? result : scalbn(result, multiple)
    }

    static func exp2(_ value: Double) -> Double {
        let steps = 256
        let redux = Double(bitPattern: 0x4338_0000_0000_0000) / Double(steps)
        let bits = value.bitPattern
        let high = (bits >> 32) & 0x7fff_ffff
        if high >= 0x408f_f000 {
            if high >= 0x4090_0000 && bits >> 63 == 0 { return value * twoTo1023 }
            if high >= 0x7ff0_0000 { return -1 / value }
            if bits >> 63 != 0 && value <= -1075 { return 0 }
        } else if high < 0x3c90_0000 {
            return 1 + value
        }
        let shifted = (value + redux).bitPattern
        var index = UInt32(truncatingIfNeeded: shifted) &+ UInt32(steps / 2)
        let scale = Int32(bitPattern: index / UInt32(steps) * UInt32(steps)) / Int32(steps)
        index %= UInt32(steps)
        let reduced = Double(bitPattern: shifted) - redux
        var offset = value - reduced
        let step = Double(bitPattern: exp2Table[2 * Int(index)])
        offset -= Double(bitPattern: exp2Table[2 * Int(index) + 1])
        let p1 = Double(bitPattern: 0x3fe6_2e42_fefa_39ef)
        let p2 = Double(bitPattern: 0x3fce_bfbd_ff82_c575)
        let p3 = Double(bitPattern: 0x3fac_6b08_d704_a0a6)
        let p4 = Double(bitPattern: 0x3f83_b2ab_88f7_0400)
        let p5 = Double(bitPattern: 0x3f55_d880_0387_5c74)
        let result = step + step * offset * (p1 + offset * (p2 + offset * (p3 + offset * (p4 + offset * p5))))
        return scalbn(result, scale)
    }

    static func expm1(_ value: Double) -> Double {
        var argument = value
        let bits = argument.bitPattern
        let high = UInt32(truncatingIfNeeded: (bits >> 32) & 0x7fff_ffff)
        let negative = bits >> 63 != 0
        if high >= 0x4043_687A {
            if argument.isNaN { return argument }
            if negative { return -1 }
            if argument > 7.09782712893383973096e+02 { return argument * twoTo1023 }
        }
        let correction: Double
        let multiple: Int32
        if high > 0x3fd6_2e42 {
            let head: Double
            let tail: Double
            if high < 0x3FF0_A2B2 {
                if !negative {
                    head = argument - ln2High
                    tail = ln2Low
                    multiple = 1
                } else {
                    head = argument + ln2High
                    tail = -ln2Low
                    multiple = -1
                }
            } else {
                multiple = int32(invLn2 * argument + (negative ? -0.5 : 0.5))
                let scaled = Double(multiple)
                head = argument - scaled * ln2High
                tail = scaled * ln2Low
            }
            argument = head - tail
            correction = (head - argument) - tail
        } else if high < 0x3c90_0000 {
            return argument
        } else {
            correction = 0
            multiple = 0
        }
        let half = 0.5 * argument
        let halfSquare = argument * half
        let series =
            1.0 + halfSquare * (-3.33333333333331316428e-02 + halfSquare * (1.58730158725481460165e-03 + halfSquare * (-7.93650757867487942473e-05 + halfSquare * (4.00821782732936239552e-06 + halfSquare * -2.01099218183624371326e-07))))
        let rest = 3.0 - series * half
        var error = halfSquare * ((series - rest) / (6.0 - argument * rest))
        if multiple == 0 { return argument - (argument * error - halfSquare) }
        error = argument * (error - correction) - correction
        error -= halfSquare
        if multiple == -1 { return 0.5 * (argument - error) - 0.5 }
        if multiple == 1 {
            if argument < -0.25 { return -2.0 * (error - (argument + 0.5)) }
            return 1.0 + 2.0 * (argument - error)
        }
        let power = Double(bitPattern: UInt64(UInt32(bitPattern: 0x3ff + multiple)) << 52)
        if multiple < 0 || multiple > 56 {
            var result = argument - error + 1.0
            result = multiple == 1024 ? result * 2.0 * twoTo1023 : result * power
            return result - 1.0
        }
        let inverse = Double(bitPattern: UInt64(UInt32(bitPattern: 0x3ff - multiple)) << 52)
        if multiple < 20 { return (argument - error + (1.0 - inverse)) * power }
        return (argument - (error + inverse) + 1.0) * power
    }
}
