import Testing

@testable import RydshiftMirror

/// `left + right` as generic code over `T: Add<Output = T>` computes it: by the witness it is handed.
func added<Witness: AddWitness>(_ left: Witness.Value, _ right: Witness.Rhs, _ witness: Witness.Type)
    throws(Panic) -> Witness.Output
{
    try Witness.add(left, right, at: testPanicLocation)
}

/// `place += value` as generic code over `T: AddAssign` computes it.
func increased<Witness: AddAssignWitness>(
    _ place: Witness.Value, _ value: Witness.Rhs, _ witness: Witness.Type
) throws(Panic) -> Witness.Value {
    var held = place
    try Witness.addAssign(MutRef(get: { held }, set: { value in held = value }), value, at: testPanicLocation)
    return held
}

@Test(.stdLocations) func anIntegersOperatorsCheckForOverflowAsRustsDo() throws {
    #expect(try added(40, 2, Integer<Int8>.Add.self) == 42)
    #expect(panicMessage { () throws(Panic) in _ = try added(Int8.max, 1, Integer<Int8>.Add.self) } == "attempt to add with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<UInt16>.Sub.sub(0, 1, at: testPanicLocation) } == "attempt to subtract with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Mul.mul(.max, 2, at: testPanicLocation) } == "attempt to multiply with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Neg.neg(.min, at: testPanicLocation) } == "attempt to negate with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Shl<UInt32>.shl(1, 32, at: testPanicLocation) } == "attempt to shift left with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<UInt8>.Shr<Int64>.shr(1, -1, at: testPanicLocation) } == "attempt to shift right with overflow")
    #expect(try Integer<UInt32>.Shl<UInt32>.shl(5, 2, at: testPanicLocation) == 20)
    #expect(try Integer<UInt8>.Not.not(0b1010) == 0b1111_0101)
    #expect(try Integer<UInt8>.BitXor.bitxor(0b1100, 0b1010) == 0b0110)
}

@Test(.stdLocations) func anIntegersWrappingOperatorsWrapAsABuildWithoutChecksDoes() throws {
    #expect(try added(Int8.max, 1, Integer<Int8>.WrappingAdd.self) == .min)
    #expect(try Integer<UInt16>.WrappingSub.sub(0, 1, at: testPanicLocation) == .max)
    #expect(try Integer<UInt64>.WrappingMul.mul(.max, 3, at: testPanicLocation) == .max &- 2)
    #expect(try Integer<Int32>.WrappingNeg.neg(.min, at: testPanicLocation) == .min)
    #expect(try Integer<Int32>.WrappingShl<UInt32>.shl(1, 33, at: testPanicLocation) == 2)
}

@Test(.stdLocations) func aDivisionPanicsAsRustsDoesWhateverTheBuildChecks() throws {
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Div.div(7, 0, at: testPanicLocation) } == "attempt to divide by zero")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Div.div(.min, -1, at: testPanicLocation) } == "attempt to divide with overflow")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Rem.rem(7, 0, at: testPanicLocation) } == "attempt to calculate the remainder with a divisor of zero")
    #expect(panicMessage { () throws(Panic) in _ = try Integer<Int32>.Rem.rem(.min, -1, at: testPanicLocation) } == "attempt to calculate the remainder with overflow")
    #expect(try Integer<Int32>.Div.div(-17, 5, at: testPanicLocation) == -3)
    #expect(try Integer<Int32>.Rem.rem(-17, 5, at: testPanicLocation) == -2)
}

@Test(.stdLocations) func aCompoundAssignmentWritesWhatItsOperatorGives() throws {
    #expect(try increased(3, 4, Integer<Int32>.AddAssign.self) == 7)
    #expect(try increased(UInt8.max, 2, Integer<UInt8>.WrappingAddAssign.self) == 1)
    var held: Int8 = .max
    let place = MutRef(get: { held }, set: { value in held = value })
    #expect(panicMessage { () throws(Panic) in try Integer<Int8>.AddAssign.addAssign(place, 1, at: testPanicLocation) } == "attempt to add with overflow")
    #expect(held == .max)
    #expect(try increased(1.5, 2.0, Floating<Double>.AddAssign.self) == 3.5)
    #expect(try increased(.SECOND, .NANOSECOND, RustDuration.AddAssign.self) == RustDuration(secs: 1, nanos: 1))
}

@Test(.stdLocations) func aFloatsOperatorsAreIEEEArithmetic() throws {
    #expect(try added(2.5, 1.0, Floating<Double>.Add.self) == 3.5)
    #expect(try Floating<Double>.Rem.rem(7.5, 2.0, at: testPanicLocation) == 1.5)
    #expect(try Floating<Double>.Rem.rem(-7.5, 2.0, at: testPanicLocation) == -1.5)
    #expect(try Floating<Float>.Neg.neg(-2.5, at: testPanicLocation) == 2.5)
    #expect(try Floating<Double>.Div.div(1, 0, at: testPanicLocation) == .infinity)
}

@Test(.stdLocations) func aBoolsOperatorsReadBothOperands() throws {
    #expect(try Boolean.Not.not(true) == false)
    #expect(try Boolean.BitXor.bitxor(true, true) == false)
    #expect(try Boolean.BitAnd.bitand(true, false) == false)
    #expect(try Boolean.BitOr.bitor(false, true) == true)
}

@Test(.stdLocations) func spansAndPointsOfTimeAreWitnessesOfTheirOperators() throws {
    #expect(try added(.SECOND, .SECOND, RustDuration.Add.self) == RustDuration(secs: 2, nanos: 0))
    #expect(try RustDuration.MulScalar.mul(3, .SECOND, at: testPanicLocation) == RustDuration(secs: 3, nanos: 0))
    #expect(panicMessage { () throws(Panic) in _ = try RustDuration.MulScalar.mul(2, .MAX, at: testPanicLocation) } == "multiplying duration by scalar should not exceed u64::MAX")
    let earlier = Instant(time: Timespec(seconds: 5, nanos: 100))
    let later = try added(earlier, .SECOND, Instant.Add.self)
    #expect(try Instant.SubInstant.sub(later, earlier, at: testPanicLocation) == .SECOND)
    #expect(try Instant.SubInstant.sub(earlier, later, at: testPanicLocation) == .ZERO)
}

@Test(.stdLocations) func aStringPlusTextPushesTheTextOntoTheStringItTakes() throws {
    let prefix = RustString(Str("ab"))
    let joined = try added(prefix, Str("cd"), RustString.Add.self)
    #expect(joined === prefix)
    #expect(joined.bytes == Array("abcd".utf8))
    #expect(try increased(RustString(Str("x")), Str("y"), RustString.AddAssign.self).bytes == Array("xy".utf8))
}
