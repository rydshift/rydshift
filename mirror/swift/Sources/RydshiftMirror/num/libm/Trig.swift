/// libm's `sin`, `cos`, `tan` and `sincos` of a double.
extension Libm {
    static func sin(_ value: Double) -> Double {
        let high = highWord(value) & 0x7fff_ffff
        if high <= 0x3fe9_21fb {
            if high < 0x3e50_0000 { return value }
            return kSin(value, 0.0, false)
        }
        if high >= 0x7ff0_0000 { return value - value }
        let (quadrant, head, tail) = remPio2(value)
        switch quadrant & 3 {
        case 0: return kSin(head, tail, true)
        case 1: return kCos(head, tail)
        case 2: return -kSin(head, tail, true)
        default: return -kCos(head, tail)
        }
    }

    static func cos(_ value: Double) -> Double {
        let high = highWord(value) & 0x7fff_ffff
        if high <= 0x3fe9_21fb {
            if high < 0x3e46_a09e && int32(value) == 0 { return 1.0 }
            return kCos(value, 0.0)
        }
        if high >= 0x7ff0_0000 { return value - value }
        let (quadrant, head, tail) = remPio2(value)
        switch quadrant & 3 {
        case 0: return kCos(head, tail)
        case 1: return -kSin(head, tail, true)
        case 2: return -kCos(head, tail)
        default: return kSin(head, tail, true)
        }
    }

    static func tan(_ value: Double) -> Double {
        let high = highWord(value) & 0x7fff_ffff
        if high <= 0x3fe9_21fb {
            if high < 0x3e40_0000 { return value }
            return kTan(value, 0.0, false)
        }
        if high >= 0x7ff0_0000 { return value - value }
        let (quadrant, head, tail) = remPio2(value)
        return kTan(head, tail, quadrant & 1 != 0)
    }

    static func sincos(_ value: Double) -> (Double, Double) {
        let high = highWord(value) & 0x7fff_ffff
        if high <= 0x3fe9_21fb {
            if high < 0x3e46_a09e { return (value, 1.0) }
            return (kSin(value, 0.0, false), kCos(value, 0.0))
        }
        if high >= 0x7ff0_0000 {
            let nan = value - value
            return (nan, nan)
        }
        let (quadrant, head, tail) = remPio2(value)
        let sine = kSin(head, tail, true)
        let cosine = kCos(head, tail)
        switch quadrant & 3 {
        case 0: return (sine, cosine)
        case 1: return (cosine, -sine)
        case 2: return (-sine, -cosine)
        default: return (-cosine, sine)
        }
    }
}
