/// libm's `cbrt`, CORE-MATH's correctly rounded cube root as libm rounds it to nearest, and
/// `cbrtf`.
extension Libm {
    static func cbrt(_ value: Double) -> Double {
        let scales = [1.0, Double(bitPattern: 0x3FF4_28A2_F98D_728B), Double(bitPattern: 0x3FF9_65FE_A53D_6E3D)]
        let c0 = Double(bitPattern: 0x3FE1_B0BA_BCCF_EF9C)
        let c1 = Double(bitPattern: 0x3FE2_C9A3_E94D_1DA5)
        let c2 = Double(bitPattern: 0xBFC4_DC30_B1A1_DDBA)
        let c3 = Double(bitPattern: 0x3F97_A8D3_E4EC_9B07)
        let third = Double(bitPattern: 0x3FD5_5555_5555_5555)
        let ninth = Double(bitPattern: 0x3FCC_71C7_1C71_C71C)
        let reciprocalScales = [1.0, -1.0, 0.5, -0.5, 0.25, -0.25]
        let halfUlp = Double(bitPattern: 0x3CA0_0000_0000_0000)
        let ulp = Double(bitPattern: 0x3CB0_0000_0000_0000)
        let bits = value.bitPattern
        var mantissa = bits & 0x000F_FFFF_FFFF_FFFF
        let sign = bits >> 63
        var exponent = UInt32(truncatingIfNeeded: bits >> 52) & 0x7ff
        if (exponent + 1) & 0x7ff < 2 {
            let magnitude = bits & ~(UInt64(1) << 63)
            if exponent == 0x7ff || magnitude == 0 { return value + value }
            let shift = UInt32(magnitude.leadingZeroBitCount) - 11
            mantissa <<= shift
            mantissa &= 0x000F_FFFF_FFFF_FFFF
            exponent = exponent &- (shift - 1)
        }
        exponent = exponent &+ 3072
        let unit = mantissa | (UInt64(0x3ff) << 52)
        let rootExponent = exponent / 3
        let remainder = exponent % 3
        let scaled = Double(bitPattern: (unit + (UInt64(remainder) << 52)) | (sign << 63))
        let scale = Double(bitPattern: scales[Int(remainder)].bitPattern | (sign << 63))
        let reduced = Double(bitPattern: unit)
        let reciprocal = 1.0 / reduced
        let scaledReciprocal = reciprocal * reciprocalScales[Int(remainder << 1) | Int(sign)]
        let square = reduced * reduced
        var root = (c0 + reduced * c1) + square * (c2 + reduced * c3)
        var rootSquare = root * root
        var error = rootSquare * (root * reciprocal) - 1.0
        root -= (error * root) * (third - ninth * error)
        root *= scale
        rootSquare = root * root
        var rootSquareLow = (-rootSquare).addingProduct(root, root)
        var cube = rootSquare * root
        var cubeLow = (-cube).addingProduct(root, rootSquare) + root * rootSquareLow
        error = ((cube - scaled) + cubeLow) * scaledReciprocal
        var step = error * (root * third)
        var result = root - step
        step = (root - result) - step
        var distance = step.magnitude
        var fromHalf = (distance - halfUlp).magnitude
        var fromThreeHalves = (distance - (ulp + halfUlp)).magnitude
        let close = Double(bitPattern: 0x3B40_0000_0000_0000)
        if fromHalf < close || fromThreeHalves < close {
            rootSquare = result * result
            rootSquareLow = (-rootSquare).addingProduct(result, result)
            cube = rootSquare * result
            cubeLow = (-cube).addingProduct(result, rootSquare) + result * rootSquareLow
            error = ((cube - scaled) + cubeLow) * scaledReciprocal
            step = error * (result * third)
            root = result - step
            step = (result - root) - step
            result = root
            distance = step.magnitude
            fromHalf = (distance - halfUlp).magnitude
            fromThreeHalves = (distance - (ulp + halfUlp)).magnitude
            let closer = Double(bitPattern: 0x39D0_0000_0000_0000)
            if fromHalf < closer || fromThreeHalves < closer {
                let magnitude = scaled.magnitude
                if magnitude == Double(bitPattern: 0x4009_B782_23AA_307C) {
                    result = Double(signOf: scaled, magnitudeOf: Double(bitPattern: 0x3FF7_9D15_D0E8_D59C))
                }
                if magnitude == Double(bitPattern: 0x401A_202B_FC89_DDFF) {
                    result = Double(signOf: scaled, magnitudeOf: Double(bitPattern: 0x3FFD_E87A_A837_820F))
                }
            }
        }
        var resultBits = result.bitPattern &+ (UInt64(rootExponent &- 342 &- 1023) << 52)
        let shifted = resultBits << 30
        if shifted ^ (shifted >> 63) <= UInt64(1) << 30 {
            let probe = (result.bitPattern &+ (164 << 15)) & 0xFFFF_FFFF_FFFF_0000
            if ((Double(bitPattern: probe) - result) - step).magnitude < Double(bitPattern: 0x3C30_0000_0000_0000)
                || scaled.magnitude == 1.0
            {
                resultBits = (resultBits &+ (1 << 15)) & 0xFFFF_FFFF_FFFF_0000
            }
        }
        return Double(bitPattern: resultBits)
    }

    static func cbrtf(_ value: Float) -> Float {
        var bits = value.bitPattern
        var magnitude = bits & 0x7fff_ffff
        if magnitude >= 0x7f80_0000 { return value + value }
        if magnitude < 0x0080_0000 {
            if magnitude == 0 { return value }
            bits = (value * Float(bitPattern: 0x4b80_0000)).bitPattern
            magnitude = bits & 0x7fff_ffff
            magnitude = magnitude / 3 + 642_849_266
        } else {
            magnitude = magnitude / 3 + 709_958_130
        }
        bits &= 0x8000_0000
        bits |= magnitude
        let wide = Double(value)
        var root = Double(Float(bitPattern: bits))
        var cube = root * root * root
        root = root * (wide + wide + cube) / (wide + cube + cube)
        cube = root * root * root
        root = root * (wide + wide + cube) / (wide + cube + cube)
        return Float(root)
    }
}
