/// libm's `log`, `log1p`, `log2` and `log10` of a double.
extension Libm {
    private static let logLn2High = 6.93147180369123816490e-01
    private static let logLn2Low = 1.90821492927058770002e-10

    /// What `log`, `log2` and `log10` read of an argument: their result where it is a special
    /// case, or the argument reduced into [√2/2, √2] less one, and the power of two taken out.
    private enum LogArgument {
        case special(Double)
        case reduced(fraction: Double, exponent: Int32)
    }

    private static func logArgument(_ value: Double) -> LogArgument {
        var argument = value
        var bits = argument.bitPattern
        var high = UInt32(truncatingIfNeeded: bits >> 32)
        var exponent: Int32 = 0
        if high < 0x0010_0000 || high >> 31 != 0 {
            if bits << 1 == 0 { return .special(-1 / (argument * argument)) }
            if high >> 31 != 0 { return .special((argument - argument) / 0.0) }
            exponent -= 54
            argument *= Double(bitPattern: 0x4350_0000_0000_0000)
            bits = argument.bitPattern
            high = UInt32(truncatingIfNeeded: bits >> 32)
        } else if high >= 0x7ff0_0000 {
            return .special(argument)
        } else if high == 0x3ff0_0000 && bits << 32 == 0 {
            return .special(0)
        }
        high += 0x3ff0_0000 - 0x3fe6_a09e
        exponent += Int32(high >> 20) - 0x3ff
        high = (high & 0x000f_ffff) + 0x3fe6_a09e
        bits = UInt64(high) << 32 | (bits & 0xffff_ffff)
        return .reduced(fraction: Double(bitPattern: bits) - 1.0, exponent: exponent)
    }

    /// The series of the logarithm of one more than `fraction`, over `ratio`, its quotient by two
    /// more than it.
    private static func logSeries(_ ratio: Double) -> Double {
        let square = ratio * ratio
        let fourth = square * square
        let even = fourth * (3.999999999940941908e-01 + fourth * (2.222219843214978396e-01 + fourth * 1.531383769920937332e-01))
        let odd =
            square * (6.666666666666735130e-01 + fourth * (2.857142874366239149e-01 + fourth * (1.818357216161805012e-01 + fourth * 1.479819860511658591e-01)))
        return odd + even
    }

    static func log(_ value: Double) -> Double {
        switch logArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let halfSquare = 0.5 * fraction * fraction
            let ratio = fraction / (2.0 + fraction)
            let series = logSeries(ratio)
            let scaled = Double(exponent)
            var result = ratio * (halfSquare + series)
            result = result + scaled * logLn2Low
            result = result - halfSquare
            result = result + fraction
            return result + scaled * logLn2High
        }
    }

    static func log2(_ value: Double) -> Double {
        switch logArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let halfSquare = 0.5 * fraction * fraction
            let ratio = fraction / (2.0 + fraction)
            let series = logSeries(ratio)
            let head = zeroLowWord(fraction - halfSquare)
            let tail = fraction - head - halfSquare + ratio * (halfSquare + series)
            let inverseHigh = 1.44269504072144627571e+00
            let inverseLow = 1.67517131648865118353e-10
            var valueHigh = head * inverseHigh
            var valueLow = (tail + head) * inverseLow + tail * inverseHigh
            let scaled = Double(exponent)
            let sum = scaled + valueHigh
            valueLow += (scaled - sum) + valueHigh
            valueHigh = sum
            return valueLow + valueHigh
        }
    }

    static func log10(_ value: Double) -> Double {
        switch logArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let halfSquare = 0.5 * fraction * fraction
            let ratio = fraction / (2.0 + fraction)
            let series = logSeries(ratio)
            let head = zeroLowWord(fraction - halfSquare)
            let tail = fraction - head - halfSquare + ratio * (halfSquare + series)
            var valueHigh = head * 4.34294481878168880939e-01
            let scaled = Double(exponent)
            let power = scaled * 3.01029995663611771306e-01
            var valueLow =
                scaled * 3.69423907715893078616e-13 + (tail + head) * 2.50829467116452752298e-11 + tail * 4.34294481878168880939e-01
            let sum = power + valueHigh
            valueLow += (power - sum) + valueHigh
            valueHigh = sum
            return valueLow + valueHigh
        }
    }

    static func log1p(_ value: Double) -> Double {
        var bits = value.bitPattern
        let high = UInt32(truncatingIfNeeded: bits >> 32)
        var fraction = 0.0
        var correction = 0.0
        var exponent: Int32 = 1
        if high < 0x3fda_827a || high >> 31 > 0 {
            if high >= 0xbff0_0000 {
                if value == -1 { return value / 0.0 }
                return (value - value) / 0.0
            }
            if high << 1 < 0x3ca0_0000 << 1 { return value }
            if high <= 0xbfd2_bec4 {
                exponent = 0
                correction = 0
                fraction = value
            }
        } else if high >= 0x7ff0_0000 {
            return value
        }
        if exponent > 0 {
            bits = (1.0 + value).bitPattern
            var upper = UInt32(truncatingIfNeeded: bits >> 32)
            upper += 0x3ff0_0000 - 0x3fe6_a09e
            exponent = Int32(upper >> 20) - 0x3ff
            if exponent < 54 {
                correction = exponent >= 2 ? 1.0 - (Double(bitPattern: bits) - value) : value - (Double(bitPattern: bits) - 1.0)
                correction /= Double(bitPattern: bits)
            } else {
                correction = 0
            }
            upper = (upper & 0x000f_ffff) + 0x3fe6_a09e
            bits = UInt64(upper) << 32 | (bits & 0xffff_ffff)
            fraction = Double(bitPattern: bits) - 1.0
        }
        let halfSquare = 0.5 * fraction * fraction
        let ratio = fraction / (2.0 + fraction)
        let series = logSeries(ratio)
        let scaled = Double(exponent)
        var result = ratio * (halfSquare + series)
        result = result + (scaled * logLn2Low + correction)
        result = result - halfSquare
        result = result + fraction
        return result + scaled * logLn2High
    }
}
