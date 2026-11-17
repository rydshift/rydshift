/// libm's `hypot`, CORE-MATH's correctly rounded one as libm rounds to nearest, and `hypotf`.
/// Rounding to nearest, CORE-MATH's `1 + 2^-54` and `1 - 2^-54` are both 1, so each branch of
/// the other modes is left out.
extension Libm {
    private static let exponentMask: UInt64 = 0x7ff << 52

    static func hypot(_ first: Double, _ second: Double) -> Double {
        let firstBits = first.bitPattern
        let secondBits = second.bitPattern
        var firstExponent = firstBits & exponentMask
        var secondExponent = secondBits & exponentMask
        let firstMagnitude = first.magnitude
        let secondMagnitude = second.magnitude
        if firstExponent == exponentMask || secondExponent == exponentMask {
            let oneInfinite = (firstBits << 1 == exponentMask << 1) != (secondBits << 1 == exponentMask << 1)
            let oneNan = firstMagnitude.isNaN != secondMagnitude.isNaN
            if oneInfinite && oneNan { return .infinity }
            return firstMagnitude + secondMagnitude
        }
        let larger = firstMagnitude > secondMagnitude ? firstMagnitude : secondMagnitude
        let smaller = firstMagnitude > secondMagnitude ? secondMagnitude : firstMagnitude
        var largerBits = larger.bitPattern
        var smallerBits = smaller.bitPattern
        secondExponent = smallerBits
        if secondExponent >> 52 == 0 {
            if smallerBits == 0 { return Double(bitPattern: largerBits) }
            firstExponent = largerBits
            if firstExponent >> 52 == 0 {
                if firstExponent == 0 { return 0 }
                return hypotSubnormal(firstExponent, secondExponent)
            }
            let zeros = UInt64(secondExponent.leadingZeroBitCount)
            secondExponent <<= zeros - 11
            secondExponent &= UInt64.max >> 12
            secondExponent = secondExponent &- (UInt64(bitPattern: Int64(zeros) - 12) << 52)
            smallerBits = secondExponent
        }
        let gap = largerBits &- smallerBits
        if gap > 27 << 52 { return larger.addingProduct(Double(bitPattern: 0x3E40_0000_0000_0000), smaller) }
        let offset = Int64(0x3ff) << 52 - Int64(bitPattern: largerBits & exponentMask)
        largerBits = largerBits &+ UInt64(bitPattern: offset)
        smallerBits = smallerBits &+ UInt64(bitPattern: offset)
        let scaledLarger = Double(bitPattern: largerBits)
        let scaledSmaller = Double(bitPattern: smallerBits)
        let largerSquare = scaledLarger * scaledLarger
        let largerSquareLow = (-largerSquare).addingProduct(scaledLarger, scaledLarger)
        let smallerSquare = scaledSmaller * scaledSmaller
        let smallerSquareLow = (-smallerSquare).addingProduct(scaledSmaller, scaledSmaller)
        let sum = largerSquare + smallerSquare
        let halfInverse = 0.5 / sum
        let sumLow = ((largerSquare - sum) + smallerSquare) + (largerSquareLow + smallerSquareLow)
        var root = sum.squareRoot()
        let correction = root * halfInverse
        let remainder = sumLow - (-sum).addingProduct(root, root)
        var tail = correction * remainder
        let combined = root + tail
        tail = tail - (combined - root)
        root = combined
        var resultBits = root.bitPattern
        let tailBits = tail.magnitude.bitPattern
        let rootExponent = resultBits & exponentMask
        let distance = tailBits &+ (0x3fe << 52) &- rootExponent
        let middle = (distance &- 0x3c90_0000_0000_0000 &+ 16) >> 5
        if middle == 0 || distance < 0x39b0_0000_0000_0000 || distance > 0x3c9f_ffff_ffff_ff80 {
            resultBits = hypotHard(scaledLarger, scaledSmaller).bitPattern
        }
        resultBits = resultBits &- UInt64(bitPattern: offset)
        if resultBits >= exponentMask {
            let largest = Double(bitPattern: 0x7FEF_FFFF_FFFF_FFFF)
            return largest + largest
        }
        return Double(bitPattern: resultBits)
    }

    /// The correctly rounded root where the fast path cannot round it, by integer square roots.
    private static func hypotHard(_ larger: Double, _ smaller: Double) -> Double {
        let largerBits = larger.bitPattern
        let smallerBits = smaller.bitPattern
        var largerMantissa = (largerBits & (UInt64.max >> 12)) | UInt64(1) << 52
        var smallerMantissa = (smallerBits & (UInt64.max >> 12)) | UInt64(1) << 52
        let largerExponent = Int32(truncatingIfNeeded: largerBits >> 52)
        let smallerExponent = Int32(truncatingIfNeeded: smallerBits >> 52)
        let estimate = (larger * larger + smaller * smaller).squareRoot().bitPattern
        let shift: Int32 = 2
        var rootMantissa = estimate & (UInt64.max >> 12)
        var rootExponent = Int32(truncatingIfNeeded: estimate >> 52) - 0x3ff
        rootMantissa |= UInt64(1) << 52
        for _ in 0..<3 {
            if rootMantissa == UInt64(1) << 52 {
                rootMantissa = UInt64.max >> 11
                rootExponent -= 1
            } else {
                rootMantissa -= 1
            }
        }
        largerMantissa <<= UInt64(shift)
        var squares = largerMantissa &* largerMantissa
        let exponentGap = largerExponent - smallerExponent
        var smallerShift = shift - exponentGap
        if smallerShift >= 0 {
            smallerMantissa <<= UInt64(smallerShift)
            squares = squares &+ smallerMantissa &* smallerMantissa
        } else {
            let wideSquare = UInt128(smallerMantissa) * UInt128(smallerMantissa)
            smallerShift *= 2
            squares = squares &+ UInt64(truncatingIfNeeded: wideSquare >> UInt128(-smallerShift))
            squares |= wideSquare << UInt128(128 + smallerShift) != 0 ? 1 : 0
        }
        let scale = shift + rootExponent
        var difference: Int64
        repeat {
            rootMantissa += 1 + (rootMantissa >= UInt64(1) << 53 ? 1 : 0)
            let scaled = rootMantissa << UInt64(scale)
            difference = Int64(bitPattern: squares) &- Int64(bitPattern: scaled &* scaled)
        } while difference > 0
        if difference != 0 {
            let below = (rootMantissa << UInt64(scale)) &- (UInt64(1) << UInt64(scale - (rootMantissa <= UInt64(1) << 53 ? 1 : 0)))
            difference = Int64(bitPattern: squares) &- Int64(bitPattern: below &* below)
            if difference == 0 {
                rootMantissa -= rootMantissa & 1
            } else {
                rootMantissa = rootMantissa &+ UInt64(bitPattern: difference >> 63)
            }
        }
        if rootMantissa >= UInt64(1) << 53 {
            rootMantissa >>= 1
            rootExponent += 1
        }
        let exponent = UInt64(bitPattern: Int64(largerExponent - 1 + rootExponent))
        return Double(bitPattern: (exponent << 52) &+ rootMantissa)
    }

    /// The root of two subnormal magnitudes, `first` the larger, by an integer square root.
    private static func hypotSubnormal(_ first: UInt64, _ second: UInt64) -> Double {
        let firstValue = Double(Int64(bitPattern: first))
        let secondValue = Double(Int64(bitPattern: second))
        let doubledFirst = first << 1
        let doubledSecond = second << 1
        var root = UInt64((firstValue * firstValue + secondValue * secondValue).squareRoot())
        let doubledRoot = root << 1
        var difference = Int64(bitPattern: doubledFirst &* doubledFirst)
            &- Int64(bitPattern: doubledRoot &* doubledRoot)
            &+ Int64(bitPattern: doubledSecond &* doubledSecond)
        let sign = difference >> 63
        let unsigned = (Int64(bitPattern: root) ^ sign) - sign
        var step = sign + 1
        var increment = (unsigned << 3) + 4
        var previous: Int64
        root = root &- UInt64(bitPattern: step)
        step += sign
        repeat {
            previous = difference
            root = root &+ UInt64(bitPattern: step)
            difference = difference &- increment
            increment = increment &+ 8
        } while (difference ^ previous) > 0
        previous = (sign & difference) + (~sign & previous)
        if previous != 0 {
            let remainder = previous &- Int64(bitPattern: 4 &* root) &- 1
            if remainder != 0 {
                root = root &+ UInt64(bitPattern: (remainder >> 63) &+ 1)
            } else {
                root += root & 1
            }
        }
        return Double(bitPattern: root)
    }

    static func hypotf(_ first: Float, _ second: Float) -> Float {
        let up = Float(bitPattern: 0x6c80_0000)
        let down = Float(bitPattern: 0x1280_0000)
        var larger = first.bitPattern & 0x7fff_ffff
        var smaller = second.bitPattern & 0x7fff_ffff
        if larger < smaller { swap(&larger, &smaller) }
        var largerValue = Float(bitPattern: larger)
        var smallerValue = Float(bitPattern: smaller)
        if smaller == 0xff << 23 { return smallerValue }
        if larger >= 0xff << 23 || smaller == 0 || larger - smaller >= 25 << 23 { return largerValue + smallerValue }
        var scale: Float = 1
        if larger >= (0x7f + 60) << 23 {
            scale = up
            largerValue *= down
            smallerValue *= down
        } else if smaller < (0x7f - 60) << 23 {
            scale = down
            largerValue *= up
            smallerValue *= up
        }
        let wideLarger = Double(largerValue)
        let wideSmaller = Double(smallerValue)
        return scale * Float(wideLarger * wideLarger + wideSmaller * wideSmaller).squareRoot()
    }
}
