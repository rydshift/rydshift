import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func wrappingArithmeticWrapsAndNegatesEveryInteger() throws {
    #expect(try Wrapping<UInt8>.Add.add(250, 10, at: testPanicLocation) == 4)
    #expect(try Wrapping<UInt8>.Sub.sub(10, 250, at: testPanicLocation) == 16)
    #expect(try Wrapping<UInt8>.Mul.mul(250, 10, at: testPanicLocation) == 196)
    #expect(try Wrapping<Int8>.Div.div(Int8.min, -1, at: testPanicLocation) == Int8.min)
    #expect(try Wrapping<Int8>.Rem.rem(Int8.min, -1, at: testPanicLocation) == 0)
    #expect(try Wrapping<UInt32>.Neg.neg(1, at: testPanicLocation) == UInt32.max)
}

@Test(.stdLocations) func wrappingShiftsTakeTheAmountModuloTheWidth() throws {
    #expect(try Wrapping<UInt8>.Shl.shl(1, 9, at: testPanicLocation) == 2)
    #expect(try Wrapping<UInt8>.Shr.shr(128, 10, at: testPanicLocation) == 32)
    // `usize as u32` keeps the low bits: 2^32 + 1 shifts by one.
    #expect(try Wrapping<UInt16>.Shl.shl(1, (1 << 32) + 1, at: testPanicLocation) == 2)
}

@Test(.stdLocations) func wrappingDivisionByZeroPanicsInItsImpl() {
    #expect(throws: Panic.self) { try Wrapping<UInt32>.Div.div(1, 0, at: testPanicLocation) }
    #expect(throws: Panic.self) { try Wrapping<Int64>.Rem.rem(9, 0, at: testPanicLocation) }
}

@Test(.stdLocations) func saturatingArithmeticSaturates() throws {
    #expect(try Saturating<Int8>.Add.add(120, 120, at: testPanicLocation) == Int8.max)
    #expect(try Saturating<Int8>.Sub.sub(-100, 120, at: testPanicLocation) == Int8.min)
    #expect(try Saturating<Int8>.Mul.mul(120, -100, at: testPanicLocation) == Int8.min)
    #expect(try Saturating<UInt8>.Sub.sub(3, 5, at: testPanicLocation) == 0)
    #expect(try Saturating<Int8>.Div.div(Int8.min, -1, at: testPanicLocation) == Int8.max)
    #expect(try Saturating<Int8>.Neg.neg(Int8.min, at: testPanicLocation) == Int8.max)
}

@Test(.stdLocations) func saturatingRemainderIsTheIntegersOwn() {
    #expect(throws: Panic.self) { try Saturating<Int8>.Rem.rem(Int8.min, -1, at: testPanicLocation) }
    #expect(throws: Panic.self) { try Saturating<UInt8>.Div.div(1, 0, at: testPanicLocation) }
}

@Test func compoundAssignmentsWriteThePlace() throws {
    var counted: UInt8 = 200
    let place = MutRef(get: { counted }, set: { (written: UInt8) in counted = written })
    try Wrapping<UInt8>.AddAssign.addAssign(place, 100, at: testPanicLocation)
    #expect(counted == 44)
    try Saturating<UInt8>.SubAssign.subAssign(place, 100, at: testPanicLocation)
    #expect(counted == 0)
}

@Test func endianConversionsSwapOnALittleEndianTarget() {
    #if _endian(little)
        #expect(Integer<UInt16>.toBe(0x1234) == 0x3412)
        #expect(Integer<UInt16>.fromBe(0x3412) == 0x1234)
        #expect(Integer<UInt16>.toLe(0x1234) == 0x1234)
    #else
        #expect(Integer<UInt16>.toLe(0x1234) == 0x3412)
    #endif
}
