import Testing

@testable import RydshiftMirror

/// What `arguments` write, as text.
func text(_ arguments: Arguments) throws -> Swift.String {
    Swift.String(decoding: try arguments.written().bytes, as: UTF8.self)
}

/// A placeholder of the argument `argument`, with the options Rust's parser gives `{}`.
func placeholder(
    _ argument: Int, fill: Unicode.Scalar = " ", align: Alignment? = nil, signPlus: Bool = false,
    alternate: Bool = false, zeroPad: Bool = false, width: Count? = nil, precision: Count? = nil
) -> Piece {
    .placeholder(
        Placeholder(
            argument: argument, fill: fill, align: align, signPlus: signPlus, signMinus: false,
            alternate: alternate, zeroPad: zeroPad, debugHex: nil, width: width,
            precision: precision))
}

func display<T: FixedWidthInteger>(_ value: T) -> Argument {
    Argument { formatter throws(Panic) in try Integer<T>.Display.fmt(value, formatter) }
}

@Test func integersArePaddedAsRustPadsThem() throws {
    #expect(try text(Arguments([placeholder(0, width: .literal(5))], [display(Int32(-42))])) == "  -42")
    #expect(try text(Arguments([placeholder(0, zeroPad: true, width: .literal(6))], [display(Int32(-42))])) == "-00042")
    #expect(try text(Arguments([placeholder(0, align: .left, width: .literal(5))], [display(UInt8(7))])) == "7    ")
    #expect(try text(Arguments([placeholder(0, fill: "*", align: .center, width: .literal(6))], [display(Int64(12))])) == "**12**")
    #expect(try text(Arguments([placeholder(0, signPlus: true)], [display(Int8(3))])) == "+3")
}

@Test func aWidthMayBeAnArgument() throws {
    let arguments = Arguments(
        [.literal("["), placeholder(0, width: .argument(1)), .literal("]")],
        [display(Int16(5)), Argument(count: 3)])
    #expect(try text(arguments) == "[  5]")
}

@Test func textIsCutToThePrecisionInCharacters() throws {
    let argument = Argument { formatter throws(Panic) in
        try Str.Display.fmt(Str("héllo"), formatter)
    }
    #expect(try text(Arguments([placeholder(0, width: .literal(4), precision: .literal(2))], [argument])) == "hé  ")
}

@Test func debugEscapesAsRustDoes() throws {
    let argument = Argument { formatter throws(Panic) in
        try Str.Debug.fmt(Str("a\"b'\n\u{7f}é\u{301}"), formatter)
    }
    #expect(try text(Arguments([placeholder(0)], [argument])) == "\"a\\\"b'\\n\\u{7f}é\\u{301}\"")
}

@Test func checkedArithmeticPanicsWithRustsMessages() {
    #expect(throws: Panic.self) { try Integer<UInt8>.add(255, 1) }
    #expect(throws: Panic.self) { try Integer<Int32>.div(Int32.min, -1) }
    do {
        _ = try Integer<Int32>.rem(1, 0)
        Issue.record("a remainder by zero did not panic")
    } catch let panic {
        #expect(panic.message == Array("attempt to calculate the remainder with a divisor of zero".utf8))
    }
}

@Test func aFailedComparisonPanicsAsRustWritesIt() throws {
    let message = Arguments([.literal("of "), placeholder(0)], [display(Int32(3))])
    do {
        try Panics.assertFailed("==", display(Int32(1)), display(Int32(2)), message)
    } catch let panic {
        #expect(Swift.String(decoding: panic.message, as: UTF8.self) == "assertion `left == right` failed: of 3\n  left: 1\n right: 2")
    }
    do {
        try Panics.assertFailed("!=", display(Int32(4)), display(Int32(4)), nil)
    } catch let panic {
        #expect(Swift.String(decoding: panic.message, as: UTF8.self) == "assertion `left != right` failed\n  left: 4\n right: 4")
    }
}
