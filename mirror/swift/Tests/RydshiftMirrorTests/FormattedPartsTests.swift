import Testing

@testable import RydshiftMirror

/// A sink that keeps each call it is written by, as a crate's writer would see them.
final class CallSink: FormatSink {
    var calls: [Swift.String] = []

    func writeStr(_ text: Str) throws(Panic) -> FmtResult {
        calls.append("s" + Swift.String(decoding: text.bytes, as: UTF8.self))
        return .ok(())
    }

    func writeChar(_ character: Unicode.Scalar) throws(Panic) -> FmtResult {
        calls.append("c" + Swift.String(character))
        return .ok(())
    }
}

/// The calls a formatter set up by `configure` makes writing `value` as `style`.
func floatCalls(_ value: Double, _ style: Floating<Double>.Style, _ configure: (Formatter) -> Void = { _ in }) throws -> [Swift.String] {
    let sink = CallSink()
    let formatter = Formatter(sink)
    configure(formatter)
    _ = try Floating<Double>.written(value, formatter, style)
    return sink.calls
}

@Test(.stdLocations) func aFloatIsWrittenInFlt2decParts() throws {
    #expect(try floatCalls(100, .display) == ["s1", "s00"])
    #expect(try floatCalls(100, .debug) == ["s1", "s00", "s.", "s0"])
    #expect(try floatCalls(0.000123, .display) == ["s0.", "s000", "s123"])
    // An exact rendering keeps the zeros up to the precision among its digits.
    #expect(try floatCalls(12.375, .display) { formatter in formatter.precision = 6 } == ["s12", "s.", "s375000"])
    #expect(try floatCalls(12.375, .lowerExponent) == ["s1", "s.", "s2375", "se", "s1"])
    #expect(try floatCalls(0.000123, .lowerExponent) == ["s1", "s.", "s23", "se-", "s4"])
    #expect(try floatCalls(0, .lowerExponent) { formatter in formatter.precision = 2 } == ["s0.", "s00", "se0"])
}

@Test(.stdLocations) func aPaddedFloatWritesItsFillsByCharacter() throws {
    #expect(try floatCalls(-2.5, .display) { formatter in formatter.width = 6 } == ["c ", "c ", "s-", "s2", "s.", "s5"])
    #expect(try floatCalls(-2.5, .display) { formatter in
        formatter.width = 6
        formatter.zeroPad = true
    } == ["s-", "c0", "c0", "s2", "s.", "s5"])
    // A sign-aware zero pad writes the sign first however empty it is.
    #expect(try floatCalls(2.5, .display) { formatter in
        formatter.width = 4
        formatter.zeroPad = true
    } == ["s", "c0", "s2", "s.", "s5"])
}

@Test(.stdLocations) func digitsPastAFloatsBoundAreARunOfZeros() throws {
    // 0.5 renders exactly in at most 62 digits; the rest of the precision is a run of zeros, and
    // a run of none writes nothing.
    let calls = try floatCalls(0.5, .display) { formatter in formatter.precision = 70 }
    #expect(calls == ["s0.", "s5" + Swift.String(repeating: "0", count: 61), "s" + Swift.String(repeating: "0", count: 8)])
    let long = try floatCalls(0.5, .display) { formatter in formatter.precision = 200 }
    #expect(long.suffix(3) == ["s" + Swift.String(repeating: "0", count: 64), "s" + Swift.String(repeating: "0", count: 64), "s" + Swift.String(repeating: "0", count: 10)])
}
