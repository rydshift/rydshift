/// libm's reduction of a large angle by π/2 (`rem_pio2_large.rs`), from 24-bit parts of it.
extension Libm {
    /// How much of the remainder a reduction gives: one double, or a head and a tail.
    enum ReducedPrecision {
        case single
        case double
    }

    /// 2/π in 24-bit limbs, as many as a reduction of a double reads, which libm keeps for
    /// targets whose pointers are 32 bits.
    private static let ipio2: [Int32] = [
        0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163,
        0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129,
        0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353, 0x39F49C,
        0x845F8B, 0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF,
        0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5, 0xF17B3D, 0x0739F7, 0x8A5292,
        0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3,
        0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA,
        0x73A8C9, 0x60E27B, 0xC08C6B,
    ]

    private static let pio2Parts: [Double] = [
        1.57079625129699707031e+00, 7.54978941586159635335e-08, 5.39030252995776476554e-15,
        3.28200341580791294123e-22, 1.27065575308067607349e-29, 1.22933308981111328932e-36,
        2.73370053816464559624e-44, 2.16741683877804819444e-51,
    ]

    /// The quadrant's low three bits and the remainder of `parts`, an angle of exponent `exponent`
    /// in 24-bit parts, reduced by π/2.
    static func remPio2Large(_ parts: [Double], _ exponent: Int32, _ precision: ReducedPrecision)
        -> (Int32, [Double])
    {
        let twoTo24 = Double(bitPattern: 0x4170_0000_0000_0000)
        let twoToMinus24 = Double(bitPattern: 0x3E70_0000_0000_0000)
        var limbs = [Double](repeating: 0, count: 20)
        var sums = [Double](repeating: 0, count: 20)
        var products = [Double](repeating: 0, count: 20)
        var chunks = [Int32](repeating: 0, count: 20)
        let terms: Int = precision == .single ? 3 : 4
        let lastPart = parts.count - 1
        var skipped = (exponent - 3) / 24
        if skipped < 0 { skipped = 0 }
        var shift = exponent - 24 * (skipped + 1)
        let start = Int(skipped)
        var limb = start - lastPart
        for index in 0...(lastPart + terms) {
            limbs[index] = limb < 0 ? 0 : Double(ipio2[limb])
            limb += 1
        }
        for index in 0...terms {
            var sum = 0.0
            for part in 0...lastPart { sum += parts[part] * limbs[lastPart + index - part] }
            sums[index] = sum
        }
        var top = terms
        var value: Double
        var quadrant: Int32
        var high: Int32
        while true {
            var chunk = 0
            value = sums[top]
            var index = top
            while index >= 1 {
                let carried = Double(int32(twoToMinus24 * value))
                chunks[chunk] = int32(value - twoTo24 * carried)
                value = sums[index - 1] + carried
                chunk += 1
                index -= 1
            }
            value = scalbn(value, shift)
            value -= 8.0 * (value * 0.125).rounded(.down)
            quadrant = int32(value)
            value -= Double(quadrant)
            high = 0
            if shift > 0 {
                let carried = chunks[top - 1] >> (24 - shift)
                quadrant += carried
                chunks[top - 1] -= carried << (24 - shift)
                high = chunks[top - 1] >> (23 - shift)
            } else if shift == 0 {
                high = chunks[top - 1] >> 23
            } else if value >= 0.5 {
                high = 2
            }
            if high > 0 {
                quadrant += 1
                var borrow: Int32 = 0
                for index in 0..<top {
                    let held = chunks[index]
                    if borrow == 0 {
                        if held != 0 {
                            borrow = 1
                            chunks[index] = 0x100_0000 - held
                        }
                    } else {
                        chunks[index] = 0xff_ffff - held
                    }
                }
                if shift > 0 {
                    switch shift {
                    case 1: chunks[top - 1] &= 0x7f_ffff
                    case 2: chunks[top - 1] &= 0x3f_ffff
                    default: break
                    }
                }
                if high == 2 {
                    value = 1 - value
                    if borrow != 0 { value -= scalbn(1, shift) }
                }
            }
            if value == 0 {
                var bits: Int32 = 0
                var index = top - 1
                while index >= terms {
                    bits |= chunks[index]
                    index -= 1
                }
                if bits == 0 {
                    var needed = 1
                    while chunks[terms - needed] == 0 { needed += 1 }
                    for index in (top + 1)...(top + needed) {
                        limbs[lastPart + index] = Double(ipio2[start + index])
                        var sum = 0.0
                        for part in 0...lastPart { sum += parts[part] * limbs[lastPart + index - part] }
                        sums[index] = sum
                    }
                    top += needed
                    continue
                }
            }
            break
        }
        if value == 0 {
            top -= 1
            shift -= 24
            while chunks[top] == 0 {
                top -= 1
                shift -= 24
            }
        } else {
            value = scalbn(value, -shift)
            if value >= twoTo24 {
                let carried = Double(int32(twoToMinus24 * value))
                chunks[top] = int32(value - twoTo24 * carried)
                top += 1
                shift += 24
                chunks[top] = int32(carried)
            } else {
                chunks[top] = int32(value)
            }
        }
        var scale = scalbn(1, shift)
        var index = top
        while index >= 0 {
            sums[index] = scale * Double(chunks[index])
            scale *= twoToMinus24
            index -= 1
        }
        index = top
        while index >= 0 {
            var sum = 0.0
            var term = 0
            while term <= terms && term <= top - index {
                sum += pio2Parts[term] * sums[index + term]
                term += 1
            }
            products[top - index] = sum
            index -= 1
        }
        var sum = 0.0
        index = top
        while index >= 0 {
            sum += products[index]
            index -= 1
        }
        let head = high == 0 ? sum : -sum
        switch precision {
        case .single:
            return (quadrant & 7, [head])
        case .double:
            var tail = products[0] - sum
            if top >= 1 {
                for index in 1...top { tail += products[index] }
            }
            return (quadrant & 7, [head, high == 0 ? tail : -tail])
        }
    }
}
