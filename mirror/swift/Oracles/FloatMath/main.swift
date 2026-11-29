// Replays Rust's own libm (`tooling/oracles/std_oracle`'s `float_math_oracle`, on standard input)
// through the runtime's port: every case of every float function, against the bits Rust's gave.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import RydshiftMirror

/// The runtime's function of each width a line names.
func doubleFunction(_ name: Substring) -> ((Double, Double) -> Double)? {
    typealias Math = Floating<Double>
    switch name {
    case "powf": return { first, second in Math.powf(first, second) }
    case "hypot": return { first, second in Math.hypot(first, second) }
    case "atan2": return { first, second in Math.atan2(first, second) }
    case "exp": return { value, _ in Math.exp(value) }
    case "exp2": return { value, _ in Math.exp2(value) }
    case "expM1": return { value, _ in Math.expM1(value) }
    case "ln": return { value, _ in Math.ln(value) }
    case "ln1p": return { value, _ in Math.ln1p(value) }
    case "log2": return { value, _ in Math.log2(value) }
    case "log10": return { value, _ in Math.log10(value) }
    case "cbrt": return { value, _ in Math.cbrt(value) }
    case "sin": return { value, _ in Math.sin(value) }
    case "cos": return { value, _ in Math.cos(value) }
    case "tan": return { value, _ in Math.tan(value) }
    case "asin": return { value, _ in Math.asin(value) }
    case "acos": return { value, _ in Math.acos(value) }
    case "atan": return { value, _ in Math.atan(value) }
    case "sinh": return { value, _ in Math.sinh(value) }
    case "cosh": return { value, _ in Math.cosh(value) }
    case "tanh": return { value, _ in Math.tanh(value) }
    case "asinh": return { value, _ in Math.asinh(value) }
    case "acosh": return { value, _ in Math.acosh(value) }
    default: return nil
    }
}

func singleFunction(_ name: Substring) -> ((Float, Float) -> Float)? {
    typealias Math = Floating<Float>
    switch name {
    case "powf": return { first, second in Math.powf(first, second) }
    case "hypot": return { first, second in Math.hypot(first, second) }
    case "atan2": return { first, second in Math.atan2(first, second) }
    case "exp": return { value, _ in Math.exp(value) }
    case "exp2": return { value, _ in Math.exp2(value) }
    case "expM1": return { value, _ in Math.expM1(value) }
    case "ln": return { value, _ in Math.ln(value) }
    case "ln1p": return { value, _ in Math.ln1p(value) }
    case "log2": return { value, _ in Math.log2(value) }
    case "log10": return { value, _ in Math.log10(value) }
    case "cbrt": return { value, _ in Math.cbrt(value) }
    case "sin": return { value, _ in Math.sin(value) }
    case "cos": return { value, _ in Math.cos(value) }
    case "tan": return { value, _ in Math.tan(value) }
    case "asin": return { value, _ in Math.asin(value) }
    case "acos": return { value, _ in Math.acos(value) }
    case "atan": return { value, _ in Math.atan(value) }
    case "sinh": return { value, _ in Math.sinh(value) }
    case "cosh": return { value, _ in Math.cosh(value) }
    case "tanh": return { value, _ in Math.tanh(value) }
    case "asinh": return { value, _ in Math.asinh(value) }
    case "acosh": return { value, _ in Math.acosh(value) }
    default: return nil
    }
}

var checked: [String: Int] = [:]
var differing: [String: Int] = [:]
var shown = 0
while let line = readLine() {
    let parts = line.split(separator: " ")
    guard parts.count == 4 || parts.count == 5, let name = parts.dropFirst().first else {
        print("unreadable line: \(line)")
        exit(1)
    }
    let words = parts.dropFirst(2).compactMap { (word: Substring) in UInt64(word, radix: 16) }
    guard words.count == parts.count - 2, let expected = words.last, let first = words.first else {
        print("unreadable line: \(line)")
        exit(1)
    }
    let second = words.count == 3 ? words[1] : 0
    let key = "\(parts[0]) \(name)"
    let same: Bool
    let actual: UInt64
    if parts[0] == "f32" {
        guard let compute = singleFunction(name), let narrowFirst = UInt32(exactly: first),
            let narrowSecond = UInt32(exactly: second), let narrowExpected = UInt32(exactly: expected)
        else {
            print("unreadable line: \(line)")
            exit(1)
        }
        let result = compute(Float(bitPattern: narrowFirst), Float(bitPattern: narrowSecond))
        actual = UInt64(result.bitPattern)
        same = result.bitPattern == narrowExpected || (result.isNaN && Float(bitPattern: narrowExpected).isNaN)
    } else {
        guard let compute = doubleFunction(name) else {
            print("unreadable line: \(line)")
            exit(1)
        }
        let result = compute(Double(bitPattern: first), Double(bitPattern: second))
        actual = result.bitPattern
        same = result.bitPattern == expected || (result.isNaN && Double(bitPattern: expected).isNaN)
    }
    checked[key, default: 0] += 1
    if !same {
        differing[key, default: 0] += 1
        shown += 1
        if shown <= 20 {
            print("\(line)\n  swift: \(String(actual, radix: 16))")
        }
    }
}
for key in checked.keys.sorted() {
    print("\(key): \(checked[key] ?? 0) inputs, \(differing[key] ?? 0) differences")
}
exit(differing.isEmpty && !checked.isEmpty ? 0 : 1)
