/// libm's `logf`, `log1pf`, `log2f` and `log10f`.
extension Libm {
    private static let logfLn2High: Float = 6.9313812256e-01
    private static let logfLn2Low: Float = 9.0580006145e-06

    /// What `logf`, `log2f` and `log10f` read of an argument, as `LogArgument` does of a double.
    private enum LogfArgument {
        case special(Float)
        case reduced(fraction: Float, exponent: Int32)
    }

    private static func logfArgument(_ value: Float) -> LogfArgument {
        var argument = value
        var bits = argument.bitPattern
        var exponent: Int32 = 0
        if bits < 0x0080_0000 || bits >> 31 != 0 {
            if bits << 1 == 0 { return .special(-1 / (argument * argument)) }
            if bits >> 31 != 0 { return .special((argument - argument) / 0) }
            exponent -= 25
            argument *= Float(bitPattern: 0x4c00_0000)
            bits = argument.bitPattern
        } else if bits >= 0x7f80_0000 {
            return .special(argument)
        } else if bits == 0x3f80_0000 {
            return .special(0)
        }
        bits += 0x3f80_0000 - 0x3f35_04f3
        exponent += Int32(bits >> 23) - 0x7f
        bits = (bits & 0x007f_ffff) + 0x3f35_04f3
        return .reduced(fraction: Float(bitPattern: bits) - 1, exponent: exponent)
    }

    private static func logfSeries(_ ratio: Float) -> Float {
        let square = ratio * ratio
        let fourth = square * square
        let even = fourth * (0.40000972152 + fourth * 0.24279078841)
        let odd = square * (0.66666662693 + fourth * 0.28498786688)
        return odd + even
    }

    static func logf(_ value: Float) -> Float {
        switch logfArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let ratio = fraction / (2 + fraction)
            let series = logfSeries(ratio)
            let halfSquare = 0.5 * fraction * fraction
            let scaled = Float(exponent)
            var result = ratio * (halfSquare + series)
            result = result + scaled * logfLn2Low
            result = result - halfSquare
            result = result + fraction
            return result + scaled * logfLn2High
        }
    }

    /// The head of the logarithm of one more than `fraction`, cut to its upper bits, and the rest.
    private static func logfParts(_ fraction: Float) -> (Float, Float) {
        let ratio = fraction / (2 + fraction)
        let series = logfSeries(ratio)
        let halfSquare = 0.5 * fraction * fraction
        let head = Float(bitPattern: (fraction - halfSquare).bitPattern & 0xffff_f000)
        let tail = fraction - head - halfSquare + ratio * (halfSquare + series)
        return (head, tail)
    }

    static func log2f(_ value: Float) -> Float {
        switch logfArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let (head, tail) = logfParts(fraction)
            let inverseHigh: Float = 1.4428710938e+00
            let inverseLow: Float = -1.7605285393e-04
            var result = (tail + head) * inverseLow
            result = result + tail * inverseHigh
            result = result + head * inverseHigh
            return result + Float(exponent)
        }
    }

    static func log10f(_ value: Float) -> Float {
        switch logfArgument(value) {
        case .special(let result):
            return result
        case .reduced(let fraction, let exponent):
            let (head, tail) = logfParts(fraction)
            let scaled = Float(exponent)
            let inverseHigh: Float = 4.3432617188e-01
            var result = scaled * 7.9034151668e-07
            result = result + (tail + head) * -3.1689971365e-05
            result = result + tail * inverseHigh
            result = result + head * inverseHigh
            return result + scaled * 3.0102920532e-01
        }
    }

    static func log1pf(_ value: Float) -> Float {
        var bits = value.bitPattern
        var fraction: Float = 0
        var correction: Float = 0
        var exponent: Int32 = 1
        if bits < 0x3ed4_13d0 || bits >> 31 > 0 {
            if bits >= 0xbf80_0000 {
                if value == -1 { return value / 0 }
                return (value - value) / 0
            }
            if bits << 1 < 0x3380_0000 << 1 { return value }
            if bits <= 0xbe95_f619 {
                exponent = 0
                correction = 0
                fraction = value
            }
        } else if bits >= 0x7f80_0000 {
            return value
        }
        if exponent > 0 {
            bits = (1 + value).bitPattern
            var upper = bits
            upper += 0x3f80_0000 - 0x3f35_04f3
            exponent = Int32(upper >> 23) - 0x7f
            if exponent < 25 {
                correction = exponent >= 2 ? 1 - (Float(bitPattern: bits) - value) : value - (Float(bitPattern: bits) - 1)
                correction /= Float(bitPattern: bits)
            } else {
                correction = 0
            }
            upper = (upper & 0x007f_ffff) + 0x3f35_04f3
            fraction = Float(bitPattern: upper) - 1
        }
        let ratio = fraction / (2 + fraction)
        let series = logfSeries(ratio)
        let halfSquare = 0.5 * fraction * fraction
        let scaled = Float(exponent)
        var result = ratio * (halfSquare + series)
        result = result + (scaled * logfLn2Low + correction)
        result = result - halfSquare
        result = result + fraction
        return result + scaled * logfLn2High
    }
}
