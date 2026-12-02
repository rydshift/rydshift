import Testing

@testable import RydshiftMirror

/// The message `body` panicked with, or none where it returned.
func panicked<Value>(_ body: () throws(Panic) -> Value) -> Swift.String? {
    do {
        _ = try body()
        return nil
    } catch {
        return Swift.String(decoding: error.message, as: UTF8.self)
    }
}

@Test(.stdLocations) func integerArithmeticOverflowsAsRustsDoes() throws {
    #expect(Integer<Int8>.checkedAdd(127, 1) == nil)
    #expect(try Integer<Int8>.wrappingDiv(-128, -1, at: testPanicLocation) == -128)
    #expect(try Integer<Int8>.overflowingRem(-128, -1, at: testPanicLocation) == (0, true))
    #expect(try Integer<Int8>.saturatingDiv(-128, -1, at: testPanicLocation) == 127)
    #expect(Integer<Int8>.overflowingPow(3, 5) == (-13, true))
    #expect(Integer<Int32>.checkedPow(2, 30) == 1_073_741_824)
    #expect(Integer<Int32>.checkedPow(2, 31) == nil)
    #expect(panicked { () throws(Panic) in try Integer<Int8>.pow(2, 7) } == "attempt to exponentiate with overflow")
    #expect(panicked { () throws(Panic) in try Integer<Int8>.abs(-128) } == "attempt to negate with overflow")
    #expect([Integer<Int8>.saturatingPow(-2, 7), Integer<Int8>.saturatingPow(-2, 8), Integer<Int8>.saturatingPow(-2, 9)] == [-128, 127, -128])
    #expect([Integer<Int8>.saturatingAdd(100, 100), Integer<Int8>.saturatingSub(-100, 100), Integer<Int8>.saturatingMul(-100, 2)] == [127, -128, -128])
    #expect(Integer<UInt8>.saturatingSub(5, 9) == 0)
}

@Test(.stdLocations) func integerSignsAsRustsAre() throws {
    #expect(Integer<Int8>.checkedAbs(-128) == nil)
    #expect(Integer<Int8>.wrappingAbs(-128) == -128)
    #expect(Integer<Int8>.saturatingAbs(-128) == 127)
    #expect(Integer<Int8>.overflowingAbs(-128) == (-128, true))
    #expect(Integer<Int8>.unsignedAbs(-128) == 128)
    #expect(Integer<Int8>.saturatingNeg(-128) == 127)
    #expect(Integer<UInt8>.checkedNeg(0) == 0)
    #expect(Integer<UInt8>.overflowingNeg(1) == (255, true))
    #expect(Integer<Int32>.signum(-7) == -1)
    #expect(Integer<Int8>.absDiff(-128, 127) == 255)
}

@Test(.stdLocations) func euclideanDivisionAsRustsIs() throws {
    #expect(try Integer<Int32>.remEuclid(-7, 3, at: testPanicLocation) == 2)
    #expect(try Integer<Int32>.divEuclid(-7, 3, at: testPanicLocation) == -3)
    #expect(try Integer<Int32>.remEuclid(-7, -3, at: testPanicLocation) == 2)
    #expect(try Integer<Int32>.divEuclid(-7, -3, at: testPanicLocation) == 3)
    #expect(panicked { () throws(Panic) in try Integer<Int32>.remEuclid(Int32.min, -1, at: testPanicLocation) } == "attempt to calculate the remainder with overflow")
    #expect(panicked { () throws(Panic) in try Integer<UInt32>.divEuclid(1, 0, at: testPanicLocation) } == "attempt to divide by zero")
    #expect(Integer<Int32>.checkedRemEuclid(Int32.min, -1) == nil)
}

@Test(.stdLocations) func rootsAndLogarithmsAsRustsAre() throws {
    #expect(Integer<UInt32>.isqrt(99) == 9)
    #expect(Integer<UInt64>.isqrt(UInt64.max) == 4_294_967_295)
    #expect(try Integer<Int8>.isqrt(Int8.max, at: testPanicLocation) == 11)
    #expect(panicked { () throws(Panic) in try Integer<Int32>.isqrt(-1, at: testPanicLocation) } == "argument of integer square root cannot be negative")
    #expect(panicked { () throws(Panic) in try Integer<UInt32>.ilog(0, 10, at: testPanicLocation) } == "argument of integer logarithm must be positive")
    #expect(panicked { () throws(Panic) in try Integer<UInt32>.ilog(0, 1, at: testPanicLocation) } == "base of integer logarithm must be at least 2")
    #expect(Integer<UInt64>.checkedIlog10(1000) == 3)
    #expect(try Integer<UInt8>.ilog2(1, at: testPanicLocation) == 0)
    #expect(Integer<Int32>.checkedIlog2(-5) == nil)
    #expect(try Integer<Int32>.ilog(80, 3, at: testPanicLocation) == 3)
}

@Test(.stdLocations) func bitsAndBytesAsRustsAre() throws {
    #expect(Integer<UInt8>.rotateLeft(0b1000_0001, 1) == 3)
    #expect(Integer<Int8>.rotateRight(1, 1) == -128)
    #expect(Integer<UInt32>.rotateLeft(0x1234_5678, 36) == 591_751_041)
    #expect(Integer<UInt16>.reverseBits(1) == 32768)
    #expect(Integer<Int8>.reverseBits(-2) == 127)
    #expect(Integer<UInt16>.toBeBytes(0x1234) == [18, 52])
    #expect(Integer<UInt32>.fromLeBytes([1, 0, 0, 0]) == 1)
    #expect(Integer<Int32>.leadingOnes(-1) == 32)
    #expect(Integer<UInt8>.trailingOnes(7) == 3)
    #expect(Integer<Int16>.countZeros(-1) == 0)
    #expect(Integer<UInt16>.swapBytes(0x1234) == 13330)
    #expect(Integer<UInt8>.checkedShl(1, 8) == nil)
    #expect(Integer<UInt8>.overflowingShl(1, 9) == (2, true))
    #expect(Integer<Int8>.wrappingShl(1, UInt32(9)) == 2)
    #expect(Integer<Int8>.checkedShr(-128, 7) == -1)
}

@Test(.stdLocations) func powersOfTwoAsRustsAre() throws {
    #expect(try Integer<UInt8>.nextPowerOfTwo(0) == 1)
    #expect(Integer<UInt8>.checkedNextPowerOfTwo(128) == 128)
    #expect(Integer<UInt8>.checkedNextPowerOfTwo(129) == nil)
    #expect(Integer<UInt8>.wrappingNextPowerOfTwo(200) == 0)
    #expect(panicked { () throws(Panic) in try Integer<UInt8>.nextPowerOfTwo(129) } == "attempt to add with overflow")
    #expect(Integer<UInt32>.isMultipleOf(12, 0) == false)
    #expect(Integer<UInt32>.isMultipleOf(0, 0) == true)
}

@Test(.stdLocations) func asciiBytesAsRustReadsThem() throws {
    #expect(Integer<UInt8>.toAsciiLowercase(0x41) == 97)
    #expect(Integer<UInt8>.toAsciiUppercase(0x7A) == 90)
    #expect(Integer<UInt8>.isAsciiWhitespace(0x0B) == false)
    #expect(Integer<UInt8>.isAsciiPunctuation(0x7E) == true)
    #expect(Integer<UInt8>.eqIgnoreAsciiCase(0x61, 0x41) == true)
}

@Test(.stdLocations) func floatMethodsAsRustsAre() throws {
    #expect(Floating<Double>.classify(Double.nan) == "Nan")
    #expect(Floating<Double>.classify(-Double.infinity) == "Infinite")
    #expect(Floating<Double>.classify(-0.0) == "Zero")
    #expect(Floating<Double>.classify(Double.leastNonzeroMagnitude) == "Subnormal")
    #expect(Floating<Double>.classify(1) == "Normal")
    #expect(Floating<Float>.classify(Float.leastNonzeroMagnitude) == "Subnormal")
    #expect(Floating<Double>.powi(1.1, 7) == 1.9487171000000012)
    #expect(Floating<Double>.powi(1.1, -3) == 0.7513148009015775)
    #expect(Floating<Double>.powi(2, Int32.min) == 0)
    #expect(Floating<Float>.powi(1.1, 7) == 1.9487174)
    let zeros = [Floating<Double>.min(0, -0.0), Floating<Double>.max(-0.0, 0)]
    #expect(zeros.map { (zero: Double) in zero.sign } == [.minus, .plus])
    #expect(Floating<Double>.min(Double.nan, 1) == 1)
    #expect(Floating<Double>.max(1, Double.nan) == 1)
    #expect(Floating<Double>.minimum(-0.0, 0).sign == .minus)
    #expect(Floating<Double>.maximum(1, Double.nan).isNaN)
    #expect(panicked { () throws(Panic) in try Floating<Double>.clamp(1, Double.nan, 1) } == "min > max, or either was NaN. min = NaN, max = 1.0")
    #expect(panicked { () throws(Panic) in try Floating<Float>.clamp(1, 2, 1.5) } == "min > max, or either was NaN. min = 2.0, max = 1.5")
    #expect(Floating<Double>.totalCmp(-0.0, 0) == .Less)
    #expect(Floating<Double>.totalCmp(Double.nan, Double.infinity) == .Greater)
    #expect(Floating<Double>.totalCmp(-Double.nan, -Double.infinity) == .Less)
    #expect(Floating<Double>.nextUp(-0.0) == Double.leastNonzeroMagnitude)
    #expect(Floating<Double>.signum(-0.0) == -1)
    #expect(Floating<Double>.fract(-1.5) == -0.5)
    #expect(Floating<Double>.divEuclid(-7, 2) == -4)
    #expect(Floating<Double>.remEuclid(-7, 2) == 1)
    #expect(Floating<Float>.toDegrees(Float.pi) == 180)
    #expect(Floating<Float>.toRadians(180) == 3.1415927)
    #expect(Floating<Double>.toBits(1) == 4_607_182_418_800_017_408)
    #expect(Floating<Float>.fromBits(0x3f80_0000) == 1)
    #expect([Floating<Double>.round(2.5), Floating<Double>.roundTiesEven(2.5), Floating<Double>.trunc(-2.5)] == [3, 2, -2])
    #expect(Floating<Double>.mulAdd(2, 3, 1) == 7)
    #expect(Floating<Double>.copysign(-3, 0) == 3)
    #expect(Floating<Double>.absSub(2.5, -0.75) == 3.25)
    #expect(Floating<Double>.absSub(-0.75, 2.5).bitPattern == 0)
    #expect(Floating<Double>.absSub(-0.0, 0).bitPattern == 0)
    #expect(Floating<Double>.absSub(Double.nan, 1).isNaN)
    #expect(Floating<Float>.absSub(0.75, Float.nan).isNaN)
    #expect(Floating<Float>.absSub(1, 0x1p-30) == 1)
    #expect(Floating<Double>.toBits(Floating<Double>.signum(Double.nan)) == 9_221_120_237_041_090_560)
}

@Test(.stdLocations) func conversionsReportWhatRustsDo() throws {
    let tooLarge = Integer<Int8>.tryFrom(Int32(300))
    #expect(tooLarge.isOk == false)
    #expect(tooLarge.errValue == TryFromIntError(.posOverflow))
    #expect(Integer<Int8>.tryFrom(Int32(-200)).errValue == TryFromIntError(.negOverflow))
    #expect(Integer<UInt8>.tryFrom(Int8(-1)).errValue == TryFromIntError(.negOverflow))
    #expect(Integer<UInt16>.tryFrom(UInt64(65535)).okValue == 65535)
    #expect(Char.tryFrom(0xD800).isOk == false)
    #expect(Char.tryFrom(0x41).okValue == "A")
    let error = Argument { (formatter: Formatter) throws(Panic) in try TryFromIntError.Display.fmt(TryFromIntError(.posOverflow), formatter) }
    #expect(try text(Arguments([placeholder(0)], [error])) == "number too large to fit in target type")
    let debugged = Argument { (formatter: Formatter) throws(Panic) in try TryFromIntError.Debug.fmt(TryFromIntError(.posOverflow), formatter) }
    #expect(try text(Arguments([placeholder(0, alternate: true)], [debugged])) == "TryFromIntError(\n    PosOverflow,\n)")
    let character = Argument { (formatter: Formatter) throws(Panic) in try CharTryFromError.Debug.fmt(CharTryFromError(), formatter) }
    #expect(try text(Arguments([placeholder(0)], [character])) == "CharTryFromError(())")
    let byte = Integer<UInt8>.tryFrom("ÿ")
    let largeByte = Integer<UInt8>.tryFrom("Ā")
    let short = Integer<UInt16>.tryFrom("⚧")
    #expect(byte == .ok(255))
    #expect(!largeByte.isOk)
    #expect(short == .ok(0x26A7))
}
