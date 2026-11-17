/// Rust's own libm, ported: the float functions Rust computes where it brings its own, the same
/// on every platform and processor, which parity's native reference computes with too. Each is
/// the Rust source's steps in its order, so that every result is the same to the last bit.
enum Libm {
    /// The upper 32 bits of `value`.
    static func highWord(_ value: Double) -> UInt32 {
        UInt32(truncatingIfNeeded: value.bitPattern >> 32)
    }

    /// The lower 32 bits of `value`.
    static func lowWord(_ value: Double) -> UInt32 {
        UInt32(truncatingIfNeeded: value.bitPattern)
    }

    /// The double of the words `high` and `low`.
    static func fromWords(_ high: UInt32, _ low: UInt32) -> Double {
        Double(bitPattern: UInt64(high) << 32 | UInt64(low))
    }

    /// `value` with its lower 32 bits cleared.
    static func zeroLowWord(_ value: Double) -> Double {
        Double(bitPattern: value.bitPattern & 0xFFFF_FFFF_0000_0000)
    }

    /// Rust's `value as i32`: toward zero, saturated at the ends, and 0 of a NaN.
    static func int32(_ value: Double) -> Int32 {
        if value.isNaN { return 0 }
        if value >= 2_147_483_647 { return Int32.max }
        if value <= -2_147_483_648 { return Int32.min }
        return Int32(value)
    }

    /// Rust's `value as i32` of an `f32`.
    static func int32(_ value: Float) -> Int32 {
        int32(Double(value))
    }

    /// `value` times two to the `exponent`, as libm's generic `scalbn` scales it.
    static func scalbn(_ value: Double, _ exponent: Int32) -> Double {
        var scaled = value
        var remaining = exponent
        let expMax: Int32 = 1023
        let expMin: Int32 = -1022
        if remaining > expMax {
            scaled *= Double(bitPattern: 0x7FE0_0000_0000_0000)
            remaining -= expMax
            if remaining > expMax {
                scaled *= Double(bitPattern: 0x7FE0_0000_0000_0000)
                remaining -= expMax
                if remaining > expMax { remaining = expMax }
            }
        } else if remaining < expMin {
            // Two to the least normal exponent, times two to the significand's 53 bits.
            let factor = Double(bitPattern: 0x0010_0000_0000_0000) * Double(bitPattern: 0x4340_0000_0000_0000)
            let add: Int32 = 1022 - 53
            scaled *= factor
            remaining += add
            if remaining < expMin {
                scaled *= factor
                remaining += add
                if remaining < expMin { remaining = expMin }
            }
        }
        return scaled * Double(bitPattern: UInt64(UInt32(bitPattern: 1023 + remaining)) << 52)
    }

    /// `value` times two to the `exponent`, as libm's generic `scalbn` scales an `f32`.
    static func scalbnf(_ value: Float, _ exponent: Int32) -> Float {
        var scaled = value
        var remaining = exponent
        let expMax: Int32 = 127
        let expMin: Int32 = -126
        if remaining > expMax {
            scaled *= Float(bitPattern: 0x7F00_0000)
            remaining -= expMax
            if remaining > expMax {
                scaled *= Float(bitPattern: 0x7F00_0000)
                remaining -= expMax
                if remaining > expMax { remaining = expMax }
            }
        } else if remaining < expMin {
            let factor = Float(bitPattern: 0x0080_0000) * Float(bitPattern: 0x4B80_0000)
            let add: Int32 = 126 - 24
            scaled *= factor
            remaining += add
            if remaining < expMin {
                scaled *= factor
                remaining += add
                if remaining < expMin { remaining = expMin }
            }
        }
        return scaled * Float(bitPattern: UInt32(bitPattern: 127 + remaining) << 23)
    }
}
