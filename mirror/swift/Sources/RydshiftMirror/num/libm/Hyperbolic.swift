/// libm's `sinh`, `cosh` and `tanh` of a double and of an `f32`, and the scaled exponential they
/// take of a large argument (`expo2.rs`, `k_expo2.rs`, `k_expo2f.rs`).
extension Libm {
    /// `exp(value)` for an argument whose exponential overflows only once halved twice.
    private static func expo2(_ value: Double) -> Double {
        let scale = Double(bitPattern: 0x7FC0_0000_0000_0000)
        return exp(value - Double(bitPattern: 0x4096_2066_151a_dd8b)) * scale * scale
    }

    private static func expo2f(_ value: Float) -> Float {
        let scale = Float(bitPattern: UInt32(0x7f + 235 / 2) << 23)
        return expf(value - Float(bitPattern: 0x4322_e3bc)) * scale * scale
    }

    static func sinh(_ value: Double) -> Double {
        let half = value.bitPattern >> 63 != 0 ? -0.5 : 0.5
        let bits = value.bitPattern & (~UInt64(1) / 2)
        let magnitude = Double(bitPattern: bits)
        let high = UInt32(truncatingIfNeeded: bits >> 32)
        if high < 0x4086_2e42 {
            let less = expm1(magnitude)
            if high < 0x3ff0_0000 {
                if high < 0x3ff0_0000 - (26 << 20) { return value }
                return half * (2.0 * less - less * less / (less + 1.0))
            }
            return half * (less + less / (less + 1.0))
        }
        return 2.0 * half * expo2(magnitude)
    }

    static func cosh(_ value: Double) -> Double {
        let bits = value.bitPattern & 0x7fff_ffff_ffff_ffff
        let magnitude = Double(bitPattern: bits)
        let high = bits >> 32
        if high < 0x3fe6_2e42 {
            if high < 0x3ff0_0000 - (26 << 20) { return 1 }
            let less = expm1(magnitude)
            return 1 + less * less / (2 * (1 + less))
        }
        if high < 0x4086_2e42 {
            let raised = exp(magnitude)
            return 0.5 * (raised + 1 / raised)
        }
        return expo2(magnitude)
    }

    static func tanh(_ value: Double) -> Double {
        let negative = value.bitPattern >> 63 != 0
        let bits = value.bitPattern & (~UInt64(1) / 2)
        let magnitude = Double(bitPattern: bits)
        let high = UInt32(truncatingIfNeeded: bits >> 32)
        var result: Double
        if high > 0x3fe1_93ea {
            if high > 0x4034_0000 {
                result = 1.0 - 0.0 / magnitude
            } else {
                result = expm1(2.0 * magnitude)
                result = 1.0 - 2.0 / (result + 2.0)
            }
        } else if high > 0x3fd0_58ae {
            result = expm1(2.0 * magnitude)
            result = result / (result + 2.0)
        } else if high >= 0x0010_0000 {
            result = expm1(-2.0 * magnitude)
            result = -result / (result + 2.0)
        } else {
            result = magnitude
        }
        return negative ? -result : result
    }

    static func sinhf(_ value: Float) -> Float {
        let half: Float = value.bitPattern >> 31 != 0 ? -0.5 : 0.5
        let bits = value.bitPattern & 0x7fff_ffff
        let magnitude = Float(bitPattern: bits)
        if bits < 0x42b1_7217 {
            let less = expm1f(magnitude)
            if bits < 0x3f80_0000 {
                if bits < 0x3f80_0000 - (12 << 23) { return value }
                return half * (2 * less - less * less / (less + 1))
            }
            return half * (less + less / (less + 1))
        }
        return 2 * half * expo2f(magnitude)
    }

    static func coshf(_ value: Float) -> Float {
        let bits = value.bitPattern & 0x7fff_ffff
        let magnitude = Float(bitPattern: bits)
        if bits < 0x3f31_7217 {
            if bits < 0x3f80_0000 - (12 << 23) { return 1 }
            let less = expm1f(magnitude)
            return 1 + less * less / (2 * (1 + less))
        }
        if bits < 0x42b1_7217 {
            let raised = expf(magnitude)
            return 0.5 * (raised + 1 / raised)
        }
        return expo2f(magnitude)
    }

    static func tanhf(_ value: Float) -> Float {
        let negative = value.bitPattern >> 31 != 0
        let bits = value.bitPattern & 0x7fff_ffff
        let magnitude = Float(bitPattern: bits)
        let result: Float
        if bits > 0x3f0c_9f54 {
            if bits > 0x4120_0000 {
                result = 1 + 0 / magnitude
            } else {
                let less = expm1f(2 * magnitude)
                result = 1 - 2 / (less + 2)
            }
        } else if bits > 0x3e82_c578 {
            let less = expm1f(2 * magnitude)
            result = less / (less + 2)
        } else if bits >= 0x0080_0000 {
            let less = expm1f(-2 * magnitude)
            result = -less / (less + 2)
        } else {
            result = magnitude
        }
        return negative ? -result : result
    }
}
