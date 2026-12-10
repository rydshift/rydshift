import Testing

@testable import RydshiftMirror

/// How Rust's `Debug` names the outcome of parsing `text` as a `NonZero` of `T`.
private func nonZeroParsed<Number: FixedWidthInteger>(_ text: StaticString, _ type: Number.Type) -> Swift.String {
    switch Integer<Number>.nonZeroFromStr(Str(text)) {
    case .ok(let value): return "Ok(\(value))"
    case .err(let error): return "Err(\(error.kind.name))"
    }
}

@Test(.stdLocations) func aNonZeroParsesAsItsIntegerButAZero() throws {
    #expect(nonZeroParsed("+42", UInt8.self) == "Ok(42)")
    #expect(nonZeroParsed("-128", Int8.self) == "Ok(-128)")
    #expect(nonZeroParsed("0", UInt8.self) == "Err(Zero)")
    #expect(nonZeroParsed("+000", UInt64.self) == "Err(Zero)")
    #expect(nonZeroParsed("-0", Int32.self) == "Err(Zero)")
    #expect(nonZeroParsed("", UInt8.self) == "Err(Empty)")
    #expect(nonZeroParsed("-0", UInt8.self) == "Err(InvalidDigit)")
    #expect(nonZeroParsed("256", UInt8.self) == "Err(PosOverflow)")
    #expect(try Integer<UInt16>.NonZeroFromStr.fromStr(Str("0")).errValue == ParseIntError(.zero))
}

@Test(.stdLocations) func aNonZeroIsMadeOfItsIntegerButAZero() throws {
    #expect(Integer<Int16>.nonZeroTryFrom(-3).okValue == -3)
    #expect(Integer<Int16>.nonZeroTryFrom(0).errValue == TryFromIntError(.zero))
    #expect(try Integer<UInt32>.NonZeroTryFrom.tryFrom(0).errValue == TryFromIntError(.zero))
}

@Test(.stdLocations) func aNonZeroMidpointRoundsDownWithoutOverflow() {
    #expect(Integer<UInt8>.nonZeroMidpoint(1, 4) == 2)
    #expect(Integer<UInt8>.nonZeroMidpoint(4, 1) == 2)
    #expect(Integer<UInt8>.nonZeroMidpoint(255, 255) == 255)
    #expect(Integer<UInt8>.nonZeroMidpoint(254, 255) == 254)
    #expect(Integer<UInt64>.nonZeroMidpoint(UInt64.max, 1) == UInt64.max / 2 + 1)
}

@Test(.stdLocations) func aNonZeroDividesRoundingUp() {
    #expect(Integer<UInt8>.nonZeroDivCeil(1, 255) == 1)
    #expect(Integer<UInt8>.nonZeroDivCeil(3, 2) == 2)
    #expect(Integer<UInt8>.nonZeroDivCeil(4, 2) == 2)
    #expect(Integer<UInt8>.nonZeroDivCeil(255, 1) == 255)
    #expect(Integer<UInt32>.nonZeroDivCeil(7, 3) == 3)
}

/// How Rust's `Debug` names the outcome of parsing `text` in `radix` as a `NonZero` of `T`.
private func nonZeroRadixParsed<Number: FixedWidthInteger>(
    _ text: StaticString, _ radix: UInt32, _ type: Number.Type
) throws -> Swift.String {
    switch try Integer<Number>.nonZeroFromStrRadix(Str(text), radix) {
    case .ok(let value): return "Ok(\(value))"
    case .err(let error): return "Err(\(error.kind.name))"
    }
}

@Test(.stdLocations) func aNonZeroParsesInARadixAsItsIntegerButAZero() throws {
    #expect(try nonZeroRadixParsed("A", 16, UInt8.self) == "Ok(10)")
    #expect(try nonZeroRadixParsed("-z", 36, Int16.self) == "Ok(-35)")
    #expect(try nonZeroRadixParsed("00", 2, UInt32.self) == "Err(Zero)")
    #expect(try nonZeroRadixParsed("-0", 8, Int8.self) == "Err(Zero)")
    #expect(try nonZeroRadixParsed("1 ", 10, UInt8.self) == "Err(InvalidDigit)")
    #expect(try nonZeroRadixParsed("100", 16, UInt8.self) == "Err(PosOverflow)")
    #expect(try nonZeroRadixParsed("", 10, Int64.self) == "Err(Empty)")
    let panic = panicked { () throws(Panic) in try Integer<UInt8>.nonZeroFromStrRadix(Str("0"), 37) }
    #expect(panic == "from_ascii_bytes_radix: radix must lie in the range `[2, 36]` - found 37")
}

@Test(.stdLocations) func aNonZeroNegatesAsItsIntegerAtItsImplsLine() throws {
    let handed = Location(file: "caller.rs", line: 2, column: 3)
    #expect(try Integer<Int32>.NonZeroNeg.neg(5, at: handed) == -5)
    #expect(try Integer<Int8>.NonZeroNeg.neg(-127, at: handed) == 127)
    do {
        _ = try Integer<Int8>.NonZeroNeg.neg(-128, at: handed)
        Issue.record("the negation of the least `NonZero<i8>` returned")
    } catch {
        #expect(Swift.String(decoding: error.message, as: UTF8.self) == "attempt to negate with overflow")
        #expect(error.location == testPanicLocation)
    }
}
