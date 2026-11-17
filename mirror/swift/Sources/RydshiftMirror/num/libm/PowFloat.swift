/// libm's `powf` (fdlibm's `e_powf.c`).
extension Libm {
    private static let hugeFloat: Float = 1.0e30
    private static let tinyFloat: Float = 1.0e-30

    /// `value` with its lowest 12 bits cleared.
    private static func cutFloat(_ value: Float) -> Float {
        Float(bitPattern: value.bitPattern & 0xffff_f000)
    }

    static func powf(_ base: Float, _ exponent: Float) -> Float {
        let baseBits = Int32(bitPattern: base.bitPattern)
        let exponentBits = Int32(bitPattern: exponent.bitPattern)
        var baseMagnitude = baseBits & 0x7fff_ffff
        let exponentMagnitude = exponentBits & 0x7fff_ffff
        if exponentMagnitude == 0 { return 1 }
        if baseBits == 0x3f80_0000 { return 1 }
        if baseMagnitude > 0x7f80_0000 || exponentMagnitude > 0x7f80_0000 { return base + exponent }
        var integral: Int32 = 0
        if baseBits < 0 {
            if exponentMagnitude >= 0x4b80_0000 {
                integral = 2
            } else if exponentMagnitude >= 0x3f80_0000 {
                let power = (exponentMagnitude >> 23) - 0x7f
                let whole = exponentMagnitude >> (23 - power)
                if whole << (23 - power) == exponentMagnitude { integral = 2 - (whole & 1) }
            }
        }
        if exponentMagnitude == 0x7f80_0000 {
            if baseMagnitude == 0x3f80_0000 { return 1 }
            if baseMagnitude > 0x3f80_0000 { return exponentBits >= 0 ? exponent : 0 }
            return exponentBits >= 0 ? 0 : -exponent
        }
        if exponentMagnitude == 0x3f80_0000 { return exponentBits >= 0 ? base : 1 / base }
        if exponentBits == 0x4000_0000 { return base * base }
        if exponentBits == 0x3f00_0000 && baseBits >= 0 { return base.squareRoot() }
        var magnitude = base.magnitude
        if baseMagnitude == 0x7f80_0000 || baseMagnitude == 0 || baseMagnitude == 0x3f80_0000 {
            var result = magnitude
            if exponentBits < 0 { result = 1 / result }
            if baseBits < 0 {
                if (baseMagnitude - 0x3f80_0000) | integral == 0 {
                    result = (result - result) / (result - result)
                } else if integral == 1 {
                    result = -result
                }
            }
            return result
        }
        var sign: Float = 1
        if baseBits < 0 {
            if integral == 0 { return (base - base) / (base - base) }
            if integral == 1 { sign = -1 }
        }
        let head: Float
        let tail: Float
        if exponentMagnitude > 0x4d00_0000 {
            if baseMagnitude < 0x3f7f_fff8 {
                return exponentBits < 0 ? sign * hugeFloat * hugeFloat : sign * tinyFloat * tinyFloat
            }
            if baseMagnitude > 0x3f80_0007 {
                return exponentBits > 0 ? sign * hugeFloat * hugeFloat : sign * tinyFloat * tinyFloat
            }
            let less = magnitude - 1
            let series = (less * less) * (0.5 - less * (0.333333333333 - less * 0.25))
            let upper = 1.4426879883e+00 * less
            let lower = less * 7.0526075433e-06 - series * 1.4426950216e+00
            head = cutFloat(upper + lower)
            tail = lower - (head - upper)
        } else {
            (head, tail) = powfLog2(&magnitude, &baseMagnitude)
        }
        return powfExp2(exponent, head, tail, sign)
    }

    /// The base-2 logarithm of `magnitude`, whose bits less its sign are `bits`, as a head and a
    /// tail.
    private static func powfLog2(_ magnitude: inout Float, _ bits: inout Int32) -> (Float, Float) {
        let bp: [Float] = [1.0, 1.5]
        let dpHigh: [Float] = [0.0, 5.84960938e-01]
        let dpLow: [Float] = [0.0, 1.56322085e-06]
        var scale: Int32 = 0
        if bits < 0x0080_0000 {
            magnitude *= 16777216.0
            scale -= 24
            bits = Int32(bitPattern: magnitude.bitPattern)
        }
        scale += (bits >> 23) - 0x7f
        let fraction = bits & 0x007f_ffff
        let interval: Int
        bits = fraction | 0x3f80_0000
        if fraction <= 0x1cc471 {
            interval = 0
        } else if fraction < 0x5db3d7 {
            interval = 1
        } else {
            interval = 0
            scale += 1
            bits -= 0x0080_0000
        }
        magnitude = Float(bitPattern: UInt32(bitPattern: bits))
        let numerator = magnitude - bp[interval]
        let inverse = 1 / (magnitude + bp[interval])
        let ratio = numerator * inverse
        let ratioHead = cutFloat(ratio)
        let headBits = ((UInt32(bitPattern: bits) >> 1) & 0xffff_f000) | 0x2000_0000
        var sumHead = Float(bitPattern: headBits + 0x0040_0000 + (UInt32(interval) << 21))
        var sumTail = magnitude - (sumHead - bp[interval])
        let ratioTail = inverse * ((numerator - ratioHead * sumHead) - ratioHead * sumTail)
        var square = ratio * ratio
        var series =
            square * square * (6.0000002384e-01 + square * (4.2857143283e-01 + square * (3.3333334327e-01 + square * (2.7272811532e-01 + square * (2.3066075146e-01 + square * 2.0697501302e-01)))))
        series += ratioTail * (ratioHead + ratio)
        square = ratioHead * ratioHead
        sumHead = cutFloat(3.0 + square + series)
        sumTail = series - ((sumHead - 3.0) - square)
        let upper = ratioHead * sumHead
        let lower = ratioTail * sumHead + sumTail * ratio
        let productHead = cutFloat(upper + lower)
        let productTail = lower - (productHead - upper)
        let scaledHead: Float = 9.6191406250e-01 * productHead
        let scaledTail = -1.1736857402e-04 * productHead + productTail * 9.6179670095e-01 + dpLow[interval]
        let whole = Float(scale)
        let head = cutFloat(((scaledHead + scaledTail) + dpHigh[interval]) + whole)
        let tail = scaledTail - (((head - whole) - dpHigh[interval]) - scaledHead)
        return (head, tail)
    }

    /// `sign` times two to `exponent` times the logarithm `head` and `tail`.
    private static func powfExp2(_ exponent: Float, _ head: Float, _ tail: Float, _ sign: Float) -> Float {
        let exponentHead = cutFloat(exponent)
        let productLow = (exponent - exponentHead) * head + exponent * tail
        var productHigh = exponentHead * head
        var sum = productLow + productHigh
        var bits = Int32(bitPattern: sum.bitPattern)
        if bits > 0x4300_0000 {
            return sign * hugeFloat * hugeFloat
        } else if bits == 0x4300_0000 {
            if productLow + 4.2995665694e-08 > sum - productHigh { return sign * hugeFloat * hugeFloat }
        } else if bits & 0x7fff_ffff > 0x4316_0000 {
            return sign * tinyFloat * tinyFloat
        } else if UInt32(bitPattern: bits) == 0xc316_0000 && productLow <= sum - productHigh {
            return sign * tinyFloat * tinyFloat
        }
        let magnitude = bits & 0x7fff_ffff
        var power = (magnitude >> 23) - 0x7f
        var whole: Int32 = 0
        if magnitude > 0x3f00_0000 {
            whole = bits &+ (0x0080_0000 >> (power + 1))
            power = ((whole & 0x7fff_ffff) >> 23) - 0x7f
            let cut = Float(bitPattern: UInt32(bitPattern: whole) & ~(UInt32(0x007f_ffff) >> UInt32(power)))
            whole = ((whole & 0x007f_ffff) | 0x0080_0000) >> (23 - power)
            if bits < 0 { whole = -whole }
            productHigh -= cut
        }
        let cut = Float(bitPattern: (productLow + productHigh).bitPattern & 0xffff_8000)
        let upper: Float = cut * 6.93145752e-01
        let lower = (productLow - (cut - productHigh)) * 6.9314718246e-01 + cut * 1.42860654e-06
        sum = upper + lower
        let error = lower - (sum - upper)
        let square = sum * sum
        let series =
            sum - square * (1.6666667163e-01 + square * (-2.7777778450e-03 + square * (6.6137559770e-05 + square * (-1.6533901999e-06 + square * 4.1381369442e-08))))
        let rational = (sum * series) / (series - 2) - (error + sum * error)
        sum = 1 - (rational - sum)
        bits = Int32(bitPattern: sum.bitPattern)
        bits = bits &+ (whole << 23)
        if bits >> 23 <= 0 {
            sum = scalbnf(sum, whole)
        } else {
            sum = Float(bitPattern: UInt32(bitPattern: bits))
        }
        return sign * sum
    }
}
