/// libm's `expf`, `exp2f` and `expm1f`.
extension Libm {
    private static let twoTo127 = Float(bitPattern: 0x7f00_0000)
    private static let exp2fTable: [UInt64] = [
        0x3fe6a09e667f3bcd, 0x3fe7a11473eb0187, 0x3fe8ace5422aa0db, 0x3fe9c49182a3f090,
        0x3feae89f995ad3ad, 0x3fec199bdd85529c, 0x3fed5818dcfba487, 0x3feea4afa2a490da,
        0x3ff0000000000000, 0x3ff0b5586cf9890f, 0x3ff172b83c7d517b, 0x3ff2387a6e756238,
        0x3ff306fe0a31b715, 0x3ff3dea64c123422, 0x3ff4bfdad5362a27, 0x3ff5ab07dd485429,
    ]

    static func expf(_ value: Float) -> Float {
        var argument = value
        var magnitude = argument.bitPattern
        let sign = Int32(magnitude >> 31)
        magnitude &= 0x7fff_ffff
        if magnitude >= 0x42ae_ac50 {
            if magnitude > 0x7f80_0000 { return argument }
            if magnitude >= 0x42b1_7218 && sign == 0 { return argument * twoTo127 }
            if sign != 0 && magnitude >= 0x42cf_f1b5 { return 0 }
        }
        let multiple: Int32
        let head: Float
        let tail: Float
        if magnitude > 0x3eb1_7218 {
            if magnitude > 0x3f85_1592 {
                multiple = int32(1.4426950216e+00 * argument + (sign == 0 ? 0.5 : -0.5))
            } else {
                multiple = 1 - sign - sign
            }
            let scaled = Float(multiple)
            head = argument - scaled * 6.9314575195e-01
            tail = scaled * 1.4286067653e-06
            argument = head - tail
        } else if magnitude > 0x3900_0000 {
            multiple = 0
            head = argument
            tail = 0
        } else {
            return 1 + argument
        }
        let square = argument * argument
        let correction = argument - square * (1.6666625440e-1 + square * -2.7667332906e-3)
        let result = 1 + (argument * correction / (2 - correction) - tail + head)
        return multiple == 0 ? result : scalbnf(result, multiple)
    }

    static func exp2f(_ value: Float) -> Float {
        let steps: UInt32 = 16
        let redux = Float(bitPattern: 0x4b40_0000) / Float(steps)
        let bits = value.bitPattern
        let magnitude = bits & 0x7fff_ffff
        if magnitude > 0x42fc_0000 {
            if magnitude > 0x7f80_0000 { return value }
            if bits >= 0x4300_0000 && bits < 0x8000_0000 { return value * twoTo127 }
            if bits >= 0xc316_0000 { return 0 }
        } else if magnitude <= 0x3300_0000 {
            return 1 + value
        }
        let shifted = (value + redux).bitPattern
        var index = shifted &+ steps / 2
        let scale = index / steps
        let power = Double(bitPattern: UInt64(0x3ff &+ scale) << 52)
        index &= steps - 1
        let reduced = Float(bitPattern: shifted) - redux
        let offset = Double(value - reduced)
        let step = Double(bitPattern: exp2fTable[Int(index)])
        let product = step * offset
        let p1 = Double(Float(bitPattern: 0x3f31_7218))
        let p2 = Double(Float(bitPattern: 0x3e75_fdf0))
        let p3 = Double(Float(bitPattern: 0x3d63_59a4))
        let p4 = Double(Float(bitPattern: 0x3c1d_964e))
        let result = step + product * (p1 + offset * p2) + product * (offset * offset) * (p3 + offset * p4)
        return Float(result * power)
    }

    static func expm1f(_ value: Float) -> Float {
        var argument = value
        var magnitude = argument.bitPattern
        let negative = magnitude >> 31 != 0
        magnitude &= 0x7fff_ffff
        if magnitude >= 0x4195_b844 {
            if magnitude > 0x7f80_0000 { return argument }
            if negative { return -1 }
            if magnitude > 0x42b1_7217 { return argument * twoTo127 }
        }
        let multiple: Int32
        var correction: Float = 0
        if magnitude > 0x3eb1_7218 {
            let head: Float
            let tail: Float
            if magnitude < 0x3F85_1592 {
                if !negative {
                    head = argument - 6.9313812256e-01
                    tail = 9.0580006145e-06
                    multiple = 1
                } else {
                    head = argument + 6.9313812256e-01
                    tail = -9.0580006145e-06
                    multiple = -1
                }
            } else {
                multiple = int32(1.4426950216e+00 * argument + (negative ? -0.5 : 0.5))
                let scaled = Float(multiple)
                head = argument - scaled * 6.9313812256e-01
                tail = scaled * 9.0580006145e-06
            }
            argument = head - tail
            correction = (head - argument) - tail
        } else if magnitude < 0x3300_0000 {
            return argument
        } else {
            multiple = 0
        }
        let half = 0.5 * argument
        let halfSquare = argument * half
        let series = 1 + halfSquare * (-3.3333212137e-2 + halfSquare * 1.5807170421e-3)
        let rest = 3 - series * half
        var error = halfSquare * ((series - rest) / (6 - argument * rest))
        if multiple == 0 { return argument - (argument * error - halfSquare) }
        error = argument * (error - correction) - correction
        error -= halfSquare
        if multiple == -1 { return 0.5 * (argument - error) - 0.5 }
        if multiple == 1 {
            if argument < -0.25 { return -2 * (error - (argument + 0.5)) }
            return 1 + 2 * (argument - error)
        }
        let power = Float(bitPattern: UInt32(bitPattern: (0x7f + multiple) << 23))
        if multiple < 0 || multiple > 56 {
            var result = argument - error + 1
            result = multiple == 128 ? result * 2 * twoTo127 : result * power
            return result - 1
        }
        let inverse = Float(bitPattern: UInt32(bitPattern: (0x7f - multiple) << 23))
        if multiple < 23 { return (argument - error + (1 - inverse)) * power }
        return (argument - (error + inverse) + 1) * power
    }
}
