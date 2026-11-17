/// libm's `pow` of doubles (fdlibm's `e_pow.c`).
extension Libm {
    private static let huge = 1.0e300
    private static let tiny = 1.0e-300

    /// `value` with its upper 32 bits replaced by `high`.
    private static func withHighWord(_ value: Double, _ high: UInt32) -> Double {
        fromWords(high, lowWord(value))
    }

    static func pow(_ base: Double, _ exponent: Double) -> Double {
        let baseHigh = Int32(bitPattern: highWord(base))
        let baseLow = lowWord(base)
        let exponentHigh = Int32(bitPattern: highWord(exponent))
        let exponentLow = lowWord(exponent)
        var baseMagnitude = baseHigh & 0x7fff_ffff
        let exponentMagnitude = exponentHigh & 0x7fff_ffff
        if UInt32(bitPattern: exponentMagnitude) | exponentLow == 0 { return 1.0 }
        if baseHigh == 0x3ff0_0000 && baseLow == 0 { return 1.0 }
        if baseMagnitude > 0x7ff0_0000 || (baseMagnitude == 0x7ff0_0000 && baseLow != 0)
            || exponentMagnitude > 0x7ff0_0000 || (exponentMagnitude == 0x7ff0_0000 && exponentLow != 0)
        {
            return base + exponent
        }
        // 0: not an integer, 1: an odd one, 2: an even one.
        var integral: Int32 = 0
        if baseHigh < 0 {
            if exponentMagnitude >= 0x4340_0000 {
                integral = 2
            } else if exponentMagnitude >= 0x3ff0_0000 {
                let power = (exponentMagnitude >> 20) - 0x3ff
                if power > 20 {
                    let whole = Int32(bitPattern: exponentLow >> UInt32(52 - power))
                    if whole << (52 - power) == Int32(bitPattern: exponentLow) { integral = 2 - (whole & 1) }
                } else if exponentLow == 0 {
                    let whole = exponentMagnitude >> (20 - power)
                    if whole << (20 - power) == exponentMagnitude { integral = 2 - (whole & 1) }
                }
            }
        }
        if exponentLow == 0 {
            if exponentMagnitude == 0x7ff0_0000 {
                if (baseMagnitude - 0x3ff0_0000) | Int32(bitPattern: baseLow) == 0 { return 1.0 }
                if baseMagnitude >= 0x3ff0_0000 { return exponentHigh >= 0 ? exponent : 0.0 }
                return exponentHigh >= 0 ? 0.0 : -exponent
            }
            if exponentMagnitude == 0x3ff0_0000 { return exponentHigh >= 0 ? base : 1.0 / base }
            if exponentHigh == 0x4000_0000 { return base * base }
            if exponentHigh == 0x3fe0_0000 && baseHigh >= 0 { return base.squareRoot() }
        }
        var magnitude = base.magnitude
        if baseLow == 0 && (baseMagnitude == 0x7ff0_0000 || baseMagnitude == 0 || baseMagnitude == 0x3ff0_0000) {
            var result = magnitude
            if exponentHigh < 0 { result = 1.0 / result }
            if baseHigh < 0 {
                if (baseMagnitude - 0x3ff0_0000) | integral == 0 {
                    result = (result - result) / (result - result)
                } else if integral == 1 {
                    result = -result
                }
            }
            return result
        }
        var sign = 1.0
        if baseHigh < 0 {
            if integral == 0 { return (base - base) / (base - base) }
            if integral == 1 { sign = -1.0 }
        }
        let head: Double
        let tail: Double
        if exponentMagnitude > 0x41e0_0000 {
            if exponentMagnitude > 0x43f0_0000 {
                if baseMagnitude <= 0x3fef_ffff { return exponentHigh < 0 ? huge * huge : tiny * tiny }
                if baseMagnitude >= 0x3ff0_0000 { return exponentHigh > 0 ? huge * huge : tiny * tiny }
            }
            if baseMagnitude < 0x3fef_ffff { return exponentHigh < 0 ? sign * huge * huge : sign * tiny * tiny }
            if baseMagnitude > 0x3ff0_0000 { return exponentHigh > 0 ? sign * huge * huge : sign * tiny * tiny }
            let less = magnitude - 1.0
            let series = (less * less) * (0.5 - less * (0.3333333333333333333333 - less * 0.25))
            let upper = 1.44269502162933349609e+00 * less
            let lower = less * 1.92596299112661746887e-08 - series * 1.44269504088896338700e+00
            head = zeroLowWord(upper + lower)
            tail = lower - (head - upper)
        } else {
            (head, tail) = powLog2(&magnitude, &baseMagnitude)
        }
        return powExp2(exponent, head, tail, sign)
    }

    /// The base-2 logarithm of `magnitude`, whose high word less its sign is `high`, as a head and
    /// a tail.
    private static func powLog2(_ magnitude: inout Double, _ high: inout Int32) -> (Double, Double) {
        let bp = [1.0, 1.5]
        let dpHigh = [0.0, 5.84962487220764160156e-01]
        let dpLow = [0.0, 1.35003920212974897128e-08]
        var scale: Int32 = 0
        if high < 0x0010_0000 {
            magnitude *= 9007199254740992.0
            scale -= 53
            high = Int32(bitPattern: highWord(magnitude))
        }
        scale += (high >> 20) - 0x3ff
        let fraction = high & 0x000f_ffff
        let interval: Int
        high = fraction | 0x3ff0_0000
        if fraction <= 0x3988E {
            interval = 0
        } else if fraction < 0xBB67A {
            interval = 1
        } else {
            interval = 0
            scale += 1
            high -= 0x0010_0000
        }
        magnitude = withHighWord(magnitude, UInt32(bitPattern: high))
        let numerator = magnitude - bp[interval]
        let inverse = 1.0 / (magnitude + bp[interval])
        let ratio = numerator * inverse
        let ratioHead = zeroLowWord(ratio)
        let sumHead = withHighWord(
            0.0, ((UInt32(bitPattern: high) >> 1) | 0x2000_0000) + 0x0008_0000 + (UInt32(interval) << 18))
        let sumTail = magnitude - (sumHead - bp[interval])
        let ratioTail = inverse * ((numerator - ratioHead * sumHead) - ratioHead * sumTail)
        let square = ratio * ratio
        var series =
            square * square * (5.99999999999994648725e-01 + square * (4.28571428578550184252e-01 + square * (3.33333329818377432918e-01 + square * (2.72728123808534006489e-01 + square * (2.30660745775561754067e-01 + square * 2.06975017800338417784e-01)))))
        series += ratioTail * (ratioHead + ratio)
        let headSquare = ratioHead * ratioHead
        let threeHead = zeroLowWord(3.0 + headSquare + series)
        let threeTail = series - ((threeHead - 3.0) - headSquare)
        let upper = ratioHead * threeHead
        let lower = ratioTail * threeHead + threeTail * ratio
        let productHead = zeroLowWord(upper + lower)
        let productTail = lower - (productHead - upper)
        let scaledHead = 9.61796700954437255859e-01 * productHead
        let scaledTail =
            -7.02846165095275826516e-09 * productHead + productTail * 9.61796693925975554329e-01 + dpLow[interval]
        let whole = Double(scale)
        let head = zeroLowWord(((scaledHead + scaledTail) + dpHigh[interval]) + whole)
        let tail = scaledTail - (((head - whole) - dpHigh[interval]) - scaledHead)
        return (head, tail)
    }

    /// `sign` times two to `exponent` times the logarithm `head` and `tail`.
    private static func powExp2(_ exponent: Double, _ head: Double, _ tail: Double, _ sign: Double) -> Double {
        let ln2 = 6.93147180559945286227e-01
        let exponentHead = zeroLowWord(exponent)
        let productLow = (exponent - exponentHead) * head + exponent * tail
        var productHigh = exponentHead * head
        var sum = productLow + productHigh
        var high = Int32(bitPattern: highWord(sum))
        let low = Int32(bitPattern: lowWord(sum))
        if high >= 0x4090_0000 {
            if (high - 0x4090_0000) | low != 0 { return sign * huge * huge }
            if productLow + 8.0085662595372944372e-017 > sum - productHigh { return sign * huge * huge }
        } else if high & 0x7fff_ffff >= 0x4090_cc00 {
            if (UInt32(bitPattern: high) &- 0xc090_cc00) | UInt32(bitPattern: low) != 0 { return sign * tiny * tiny }
            if productLow <= sum - productHigh { return sign * tiny * tiny }
        }
        let magnitude = high & 0x7fff_ffff
        var power = (magnitude >> 20) - 0x3ff
        var whole: Int32 = 0
        if magnitude > 0x3fe0_0000 {
            whole = high &+ (0x0010_0000 >> (power + 1))
            power = ((whole & 0x7fff_ffff) >> 20) - 0x3ff
            let cut = withHighWord(0.0, UInt32(bitPattern: whole & ~(0x000f_ffff >> power)))
            whole = ((whole & 0x000f_ffff) | 0x0010_0000) >> (20 - power)
            if high < 0 { whole = -whole }
            productHigh -= cut
        }
        let cut = zeroLowWord(productLow + productHigh)
        let upper = cut * 6.93147182464599609375e-01
        let lower = (productLow - (cut - productHigh)) * ln2 + cut * -1.90465429995776804525e-09
        sum = upper + lower
        let error = lower - (sum - upper)
        let square = sum * sum
        let series =
            sum - square * (1.66666666666666019037e-01 + square * (-2.77777777770155933842e-03 + square * (6.61375632143793436117e-05 + square * (-1.65339022054652515390e-06 + square * 4.13813679705723846039e-08))))
        let rational = (sum * series) / (series - 2.0) - (error + sum * error)
        sum = 1.0 - (rational - sum)
        high = Int32(bitPattern: highWord(sum))
        high = high &+ (whole << 20)
        if high >> 20 <= 0 {
            sum = scalbn(sum, whole)
        } else {
            sum = withHighWord(sum, UInt32(bitPattern: high))
        }
        return sign * sum
    }
}
