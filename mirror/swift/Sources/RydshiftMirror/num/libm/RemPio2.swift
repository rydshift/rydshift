/// libm's reduction of an angle by multiples of π/2 (`rem_pio2.rs`): the multiple's low bits
/// and the remainder as a head and a tail.
extension Libm {
    private static let toInt = 1.5 / 2.2204460492503131e-16
    private static let invPio2 = 6.36619772367581382433e-01
    private static let pio2First = 1.57079632673412561417e+00
    private static let pio2FirstTail = 6.07710050650619224932e-11
    private static let pio2Second = 6.07710050630396597660e-11
    private static let pio2SecondTail = 2.02226624879595063154e-21
    private static let pio2Third = 2.02226624871116645580e-21
    private static let pio2ThirdTail = 8.47842766036889956997e-32

    /// The reduction of a medium angle, in up to three rounds.
    private static func medium(_ value: Double, _ high: UInt32) -> (Int32, Double, Double) {
        let rounded = value * invPio2 + toInt
        let multiple = rounded - toInt
        let quadrant = int32(multiple)
        var remainder = value - multiple * pio2First
        var correction = multiple * pio2FirstTail
        var head = remainder - correction
        let exponent = Int32(high >> 20)
        let headExponent = Int32(truncatingIfNeeded: (head.bitPattern >> 52) & 0x7ff)
        if exponent - headExponent > 16 {
            let previous = remainder
            correction = multiple * pio2Second
            remainder = previous - correction
            correction = multiple * pio2SecondTail - ((previous - remainder) - correction)
            head = remainder - correction
            let secondExponent = Int32(truncatingIfNeeded: (head.bitPattern >> 52) & 0x7ff)
            if exponent - secondExponent > 49 {
                let before = remainder
                correction = multiple * pio2Third
                remainder = before - correction
                correction = multiple * pio2ThirdTail - ((before - remainder) - correction)
                head = remainder - correction
            }
        }
        return (quadrant, head, (remainder - head) - correction)
    }

    /// The reduction of a small multiple `multiple` of π/2, of the sign `negative`.
    private static func near(_ value: Double, _ multiple: Double, _ negative: Bool) -> (Int32, Double, Double) {
        if negative {
            let reduced = value + multiple * pio2First
            let head = reduced + multiple * pio2FirstTail
            return (-Int32(multiple), head, (reduced - head) + multiple * pio2FirstTail)
        }
        let reduced = value - multiple * pio2First
        let head = reduced - multiple * pio2FirstTail
        return (Int32(multiple), head, (reduced - head) - multiple * pio2FirstTail)
    }

    static func remPio2(_ value: Double) -> (Int32, Double, Double) {
        let negative = value.bitPattern >> 63 != 0
        let high = highWord(value) & 0x7fff_ffff
        if high <= 0x400f_6a7a {
            if high & 0xfffff == 0x921fb { return medium(value, high) }
            return near(value, high <= 0x4002_d97c ? 1 : 2, negative)
        }
        if high <= 0x401c_463b {
            if high <= 0x4015_fdbc {
                if high == 0x4012_d97c { return medium(value, high) }
                return near(value, 3, negative)
            }
            if high == 0x4019_21fb { return medium(value, high) }
            return near(value, 4, negative)
        }
        if high < 0x4139_21fb { return medium(value, high) }
        if high >= 0x7ff0_0000 {
            let nan = value - value
            return (0, nan, nan)
        }
        // The angle scaled to below 2^24 and cut into three 24-bit parts.
        var bits = value.bitPattern
        bits &= ~UInt64(1) >> 12
        bits |= UInt64(0x3ff + 23) << 52
        var scaled = Double(bitPattern: bits)
        var parts: [Double] = [0, 0, 0]
        for index in 0..<2 {
            parts[index] = Double(int32(scaled))
            scaled = (scaled - parts[index]) * Double(bitPattern: 0x4170_0000_0000_0000)
        }
        parts[2] = scaled
        var last = 2
        while last != 0 && parts[last] == 0 { last -= 1 }
        let (quadrant, reduced) = remPio2Large(
            Array(parts[0...last]), Int32(bitPattern: high) >> 20 - (0x3ff + 23), .double)
        if negative { return (-quadrant, -reduced[0], -reduced[1]) }
        return (quadrant, reduced[0], reduced[1])
    }
}
