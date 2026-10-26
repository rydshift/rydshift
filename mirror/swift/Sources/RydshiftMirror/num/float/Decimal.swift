/// A float's value as decimal digits: `0.digits` × 10^`point`, with no zero leading or ending
/// the digits, and none for zero. Every finite float has one, exactly.
struct Decimal: Equatable {
    var digits: [UInt8]
    var point: Int

    /// The exact value of `significand` × 2^`exponent`.
    static func exact(_ significand: UInt64, _ exponent: Int) -> Decimal {
        var number = Natural(significand)
        if exponent >= 0 {
            number.shift(by: exponent)
            return Decimal(trimming: number.decimalDigits(), point: nil)
        }
        // m / 2^k is m × 5^k / 10^k, 5^k by as many of 5^13, the largest power in a limb.
        var remaining = -exponent
        while remaining >= 13 {
            number.multiply(by: 1_220_703_125)
            remaining -= 13
        }
        for _ in 0..<remaining { number.multiply(by: 5) }
        let digits = number.decimalDigits()
        return Decimal(trimming: digits, point: digits.count + exponent)
    }

    /// `digits`, read as an integer, or as `0.digits` × 10^`point`.
    init(trimming digits: [UInt8], point: Int?) {
        var digits = digits[...]
        var point = point ?? digits.count
        while digits.first == 0 {
            digits.removeFirst()
            point -= 1
        }
        while digits.last == 0 { digits.removeLast() }
        self.digits = Array(digits)
        self.point = digits.isEmpty ? 0 : point
    }

    /// The value rounded to its first `kept` digits, half to even.
    func rounded(keeping kept: Int) -> Decimal {
        if kept < 0 { return Decimal(trimming: [], point: 0) }
        if kept >= digits.count { return self }
        var head = Array(digits[..<kept])
        let next = digits[kept]
        let beyond = digits[(kept + 1)...].contains { digit in digit != 0 }
        let odd = (head.last ?? 0) % 2 == 1
        guard next > 5 || (next == 5 && (beyond || odd)) else {
            return Decimal(trimming: head, point: point)
        }
        var index = head.count - 1
        while index >= 0 && head[index] == 9 {
            head[index] = 0
            index -= 1
        }
        if index < 0 { return Decimal(trimming: [1] + head, point: point + 1) }
        head[index] += 1
        return Decimal(trimming: head, point: point)
    }

    /// The digits of the value as a decimal with `fraction` digits after the point.
    func fixed(_ fraction: Int) -> [UInt8] {
        var whole: [UInt8] = []
        for position in 0..<max(point, 1) {
            whole.append(position < point ? digit(position) : 0)
        }
        var text = whole.map { digit in digit + 0x30 }
        if fraction > 0 {
            text.append(0x2E)
            for position in 0..<fraction { text.append(digit(point + position) + 0x30) }
        }
        return text
    }

    /// The digit at `position` from the first, zero beyond the digits.
    func digit(_ position: Int) -> UInt8 {
        position >= 0 && position < digits.count ? digits[position] : 0
    }
}

/// A natural number of any size, in 32-bit limbs from the least significant.
struct Natural {
    var limbs: [UInt32]

    init(_ value: UInt64) {
        limbs = [UInt32(truncatingIfNeeded: value), UInt32(truncatingIfNeeded: value >> 32)]
    }

    mutating func multiply(by factor: UInt32) {
        var carry: UInt64 = 0
        for index in limbs.indices {
            let product = UInt64(limbs[index]) * UInt64(factor) + carry
            limbs[index] = UInt32(truncatingIfNeeded: product)
            carry = product >> 32
        }
        if carry > 0 { limbs.append(UInt32(carry)) }
    }

    mutating func shift(by bits: Int) {
        for _ in 0..<(bits / 32) { limbs.insert(0, at: 0) }
        let rest = bits % 32
        if rest > 0 { multiply(by: UInt32(1) << rest) }
    }

    /// Divides by `divisor`, giving the remainder.
    mutating func divide(by divisor: UInt32) -> UInt32 {
        var remainder: UInt64 = 0
        for index in limbs.indices.reversed() {
            let current = (remainder << 32) | UInt64(limbs[index])
            limbs[index] = UInt32(current / UInt64(divisor))
            remainder = current % UInt64(divisor)
        }
        while limbs.last == 0 { limbs.removeLast() }
        return UInt32(remainder)
    }

    /// The decimal digits, most significant first; none for zero.
    func decimalDigits() -> [UInt8] {
        var number = self
        while number.limbs.last == 0 { number.limbs.removeLast() }
        var chunks: [UInt32] = []
        while !number.limbs.isEmpty { chunks.append(number.divide(by: 1_000_000_000)) }
        var digits: [UInt8] = []
        for (index, chunk) in chunks.reversed().enumerated() {
            var chunkDigits: [UInt8] = []
            var rest = chunk
            for _ in 0..<9 {
                chunkDigits.append(UInt8(rest % 10))
                rest /= 10
            }
            chunkDigits.reverse()
            if index == 0 {
                while chunkDigits.first == 0 && chunkDigits.count > 1 { chunkDigits.removeFirst() }
            }
            digits += chunkDigits
        }
        return digits.count == 1 && digits[0] == 0 ? [] : digits
    }
}
