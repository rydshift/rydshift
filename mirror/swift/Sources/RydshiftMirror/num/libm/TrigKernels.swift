/// libm's sine, cosine and tangent on [-π/4, π/4] (`k_sin.rs`, `k_cos.rs`, `k_tan.rs`), of a
/// head and its tail.
extension Libm {
    private static let sinCoefficients = (
        -1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04,
        2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10
    )
    private static let cosCoefficients = (
        4.16666666666666019037e-02, -1.38888888888741095749e-03, 2.48015872894767294178e-05,
        -2.75573143513906633035e-07, 2.08757232129817482790e-09, -1.13596475577881948265e-11
    )
    private static let tanCoefficients: [Double] = [
        3.33333333333334091986e-01, 1.33333333333201242699e-01, 5.39682539762260521377e-02,
        2.18694882948595424599e-02, 8.86323982359930005737e-03, 3.59207910759131235356e-03,
        1.45620945432529025516e-03, 5.88041240820264096874e-04, 2.46463134818469906812e-04,
        7.81794442939557092300e-05, 7.14072491382608190305e-05, -1.85586374855275456654e-05,
        2.59073051863633712884e-05,
    ]
    private static let pio4 = 7.85398163397448278999e-01
    private static let pio4Tail = 3.06161699786838301793e-17

    /// The sine of `head` and `tail`; a tail of nothing where `hasTail` is false.
    static func kSin(_ head: Double, _ tail: Double, _ hasTail: Bool) -> Double {
        let (s1, s2, s3, s4, s5, s6) = sinCoefficients
        let square = head * head
        let fourth = square * square
        let series = s2 + square * (s3 + square * s4) + square * fourth * (s5 + square * s6)
        let cube = square * head
        if !hasTail { return head + cube * (s1 + square * series) }
        return head - ((square * (0.5 * tail - cube * series) - tail) - cube * s1)
    }

    static func kCos(_ head: Double, _ tail: Double) -> Double {
        let (c1, c2, c3, c4, c5, c6) = cosCoefficients
        let square = head * head
        let fourth = square * square
        let series =
            square * (c1 + square * (c2 + square * c3)) + fourth * fourth * (c4 + square * (c5 + square * c6))
        let half = 0.5 * square
        let rest = 1.0 - half
        return rest + (((1.0 - rest) - half) + (square * series - head * tail))
    }

    /// The tangent of `head` and `tail`, or where `odd` its negated reciprocal.
    static func kTan(_ head: Double, _ tail: Double, _ odd: Bool) -> Double {
        let table = tanCoefficients
        var value = head
        var rest = tail
        let high = highWord(value)
        let big = high & 0x7fff_ffff >= 0x3FE5_9428
        if big {
            if high >> 31 != 0 {
                value = -value
                rest = -rest
            }
            value = (pio4 - value) + (pio4Tail - rest)
            rest = 0.0
        }
        let square = value * value
        let fourth = square * square
        let even =
            table[1] + fourth * (table[3] + fourth * (table[5] + fourth * (table[7] + fourth * (table[9] + fourth * table[11]))))
        let oddTerms =
            square * (table[2] + fourth * (table[4] + fourth * (table[6] + fourth * (table[8] + fourth * (table[10] + fourth * table[12])))))
        let cube = square * value
        let series = rest + square * (cube * (even + oddTerms) + rest) + cube * table[0]
        let sum = value + series
        if big {
            let sign = 1.0 - 2.0 * (odd ? 1.0 : 0.0)
            let result = sign - 2.0 * (value + (series - sum * sum / (sum + sign)))
            return high >> 31 != 0 ? -result : result
        }
        if !odd { return sum }
        // -1/(value + series) to within an ulp.
        let sumHead = zeroLowWord(sum)
        let correction = series - (sumHead - value)
        let reciprocal = -1.0 / sum
        let reciprocalHead = zeroLowWord(reciprocal)
        return reciprocalHead + reciprocal * (1.0 + reciprocalHead * sumHead + reciprocalHead * correction)
    }
}
