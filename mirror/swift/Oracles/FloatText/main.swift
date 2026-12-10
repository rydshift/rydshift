// Replays Rust's text of floats (`tooling/oracles/std_oracle`'s `float_text_oracle`, on standard
// input) through the runtime: every float with every placeholder, against what Rust wrote of it.

#if canImport(Glibc)
    import Glibc
#else
    import Darwin
#endif
import RydshiftMirror

/// What `formatter` holds once `write` has written into it, or the panic that stopped it.
func rendered(_ formatter: Formatter, _ sink: ByteSink, _ write: () throws(Panic) -> FmtResult)
    -> String
{
    do {
        _ = try write()
    } catch let panic {
        return "panicked: \(String(decoding: panic.message, as: UTF8.self))"
    }
    return String(decoding: sink.bytes, as: UTF8.self)
}

/// What `format`, the `fmt` of a `Display` or an exponent's witness, writes of `value` into a
/// formatter `configure` sets the options of.
func shown<Value>(
    _ value: Value, _ format: (Value, Formatter) throws(Panic) -> FmtResult,
    _ configure: (Formatter) -> Void = { formatter in }
) -> String {
    let sink = ByteSink()
    let formatter = Formatter(sink)
    configure(formatter)
    return rendered(formatter, sink) { () throws(Panic) in try format(value, formatter) }
}

/// What `Debugged` writes of `value`.
func debugged<Debugged: DebugWitness>(_ value: Debugged.Value, _ witness: Debugged.Type) -> String {
    let sink = ByteSink()
    let formatter = Formatter(sink)
    return rendered(formatter, sink) { () throws(Panic) in try Debugged.fmt(value, formatter) }
}

/// Each placeholder of the oracle's, in its order, for a float `width` wide with `digits`
/// digits of precision.
func written<Number: BinaryFloatingPoint & LosslessStringConvertible>(
    _ value: Number, width: Int, digits: Int
) -> String {
    let display = { (value: Number, formatter: Formatter) throws(Panic) -> FmtResult in
        try Floating<Number>.Display.fmt(value, formatter)
    }
    let exponent = { (value: Number, formatter: Formatter) throws(Panic) -> FmtResult in
        try Floating<Number>.LowerExp.fmt(value, formatter)
    }
    let upperExponent = { (value: Number, formatter: Formatter) throws(Panic) -> FmtResult in
        try Floating<Number>.UpperExp.fmt(value, formatter)
    }
    return [
        shown(value, display),
        debugged(value, Floating<Number>.Debug.self),
        shown(value, exponent),
        shown(value, upperExponent),
        shown(value, display) { formatter in formatter.precision = 0 },
        shown(value, display) { formatter in formatter.precision = 1 },
        shown(value, display) { formatter in formatter.precision = 3 },
        shown(value, display) { formatter in formatter.precision = digits },
        shown(value, exponent) { formatter in formatter.precision = 2 },
        shown(value, exponent) { formatter in formatter.precision = 0 },
        shown(value, display) { formatter in formatter.signPlus = true },
        shown(value, display) { formatter in
            formatter.width = width
            formatter.align = .right
        },
        shown(value, display) { formatter in
            formatter.width = width
            formatter.align = .left
            formatter.precision = 4
        },
        shown(value, display) { formatter in
            formatter.width = width
            formatter.zeroPad = true
            formatter.precision = 3
        },
    ].joined(separator: " ")
}

var checked = 0
var failed = 0
while let line = readLine() {
    let parts = line.split(separator: " ", maxSplits: 2, omittingEmptySubsequences: false)
    guard parts.count == 3, let bits = UInt64(parts[1], radix: 16) else {
        print("unreadable line: \(line)")
        exit(1)
    }
    let actual: String
    if parts[0] == "f32", let narrow = UInt32(exactly: bits) {
        actual = written(Float(bitPattern: narrow), width: 20, digits: 9)
    } else {
        actual = written(Double(bitPattern: bits), width: 30, digits: 17)
    }
    checked += 1
    if actual != parts[2] {
        failed += 1
        if failed <= 20 {
            print("\(parts[0]) \(parts[1])\n  rust:  \(parts[2])\n  swift: \(actual)")
        }
    }
}
print("\(checked) floats checked, \(failed) written otherwise than Rust writes them")
exit(failed == 0 && checked > 0 ? 0 : 1)
