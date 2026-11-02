import Testing

@testable import RydshiftMirror

/// How Rust's `Debug` names the outcome of parsing `text` as a `NonZero` of `T`.
private func nonZeroParsed<T: FixedWidthInteger>(_ text: StaticString, _ type: T.Type) -> Swift.String {
    switch Integer<T>.nonZeroFromStr(Str(text)) {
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
