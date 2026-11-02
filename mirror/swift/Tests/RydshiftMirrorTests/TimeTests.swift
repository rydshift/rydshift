import Testing

@testable import RydshiftMirror

/// What `{:?}` of `duration` writes, with the options of `placeholder`.
func debugged(_ duration: RustDuration, _ piece: Piece = placeholder(0)) throws -> Swift.String {
    let argument = Argument { formatter throws(Panic) in try RustDuration.Debug.fmt(duration, formatter) }
    return try text(Arguments([piece], [argument]))
}

func duration(_ secs: UInt64, _ nanos: UInt32) throws -> RustDuration {
    try RustDuration.new(secs, nanos)
}

/// The message of the panic `body` ends in, as text.
func panicMessage(_ body: () throws(Panic) -> Void) -> Swift.String? {
    do {
        try body()
        return nil
    } catch let panic {
        return Swift.String(decoding: panic.message, as: UTF8.self)
    }
}

@Test(.stdLocations) func durationsAreWrittenInTheirLargestWholeUnit() throws {
    #expect(try debugged(duration(1, 500_000_000)) == "1.5s")
    #expect(try debugged(duration(0, 1_500_000)) == "1.5ms")
    #expect(try debugged(duration(0, 1_500)) == "1.5µs")
    #expect(try debugged(duration(0, 7)) == "7ns")
    #expect(try debugged(.ZERO) == "0ns")
    #expect(try debugged(duration(5, 2_500_000_000)) == "7.5s")
}

@Test(.stdLocations) func aDurationsPrecisionRoundsATieToTheEvenDigit() throws {
    let to = { (digits: Int) in placeholder(0, precision: .literal(digits)) }
    #expect(try debugged(duration(2, 500_000_000), to(0)) == "2s")
    #expect(try debugged(duration(1, 500_000_000), to(0)) == "2s")
    #expect(try debugged(duration(0, 2_250_000), to(1)) == "2.2ms")
    #expect(try debugged(duration(0, 1_005), to(2)) == "1.00µs")
    #expect(try debugged(duration(0, 999_999_999), to(3)) == "1000.000ms")
    #expect(try debugged(duration(0, 999_995_000), to(2)) == "1000.00ms")
    #expect(try debugged(duration(0, 999_999), to(0)) == "1000µs")
    #expect(try debugged(.MAX, to(0)) == "18446744073709551616s")
    #expect(try debugged(duration(1, 0), to(12)) == "1.000000000000s")
}

@Test(.stdLocations) func aDurationIsPaddedToTheWidth() throws {
    #expect(try debugged(duration(0, 1_234_567), placeholder(0, align: .right, width: .literal(12), precision: .literal(3))) == "     1.235ms")
    #expect(try debugged(duration(1, 0), placeholder(0, signPlus: true)) == "+1s")
    #expect(try debugged(duration(0, 5_000), placeholder(0, align: .center, width: .literal(9))) == "   5µs   ")
    #expect(try debugged(duration(3, 0), placeholder(0, width: .literal(8))) == "3s      ")
    #expect(try debugged(duration(0, 42), placeholder(0, fill: "*", align: .right, width: .literal(10))) == "******42ns")
    #expect(try debugged(duration(0, 1_950), placeholder(0, signPlus: true, precision: .literal(1))) == "+2.0µs")
    #expect(try debugged(duration(59, 999_999_999), placeholder(0, width: .literal(12), precision: .literal(4))) == "60.0000s    ")
}

@Test(.stdLocations) func secondsOfAFloatRoundToTheNearestNanosecond() throws {
    let f64 = { (secs: Double) in RustDuration.tryFromSecsF64(secs) }
    #expect(f64(2.7) == .ok(try duration(2, 700_000_000)))
    #expect(f64(1e-20) == .ok(.ZERO))
    #expect(f64(4.2e-7) == .ok(try duration(0, 420)))
    #expect(f64(3e10) == .ok(try duration(30_000_000_000, 0)))
    #expect(f64(0.999_999_999_6) == .ok(.SECOND))
    #expect(f64(1.999_999_999_5) == .ok(try duration(1, 999_999_999)))
    #expect(f64(5e-10) == .ok(.NANOSECOND))
    #expect(f64(2.5e-9) == .ok(try duration(0, 3)))
    #expect(f64(18446744073709549568.0) == .ok(try duration(18446744073709549568, 0)))
    #expect(f64(-0.0) == .ok(.ZERO))
    #expect(f64(-1) == .err(TryFromFloatSecsError(kind: .negative)))
    #expect(f64(.nan) == .err(TryFromFloatSecsError(kind: .overflowOrNan)))
    #expect(f64(.infinity) == .err(TryFromFloatSecsError(kind: .overflowOrNan)))
    #expect(f64(18446744073709551616.0) == .err(TryFromFloatSecsError(kind: .overflowOrNan)))
    let f32 = { (secs: Float) in RustDuration.tryFromSecsF32(secs) }
    #expect(f32(2.7) == .ok(try duration(2, 700_000_048)))
    #expect(f32(3e10) == .ok(try duration(30_000_001_024, 0)))
    #expect(f32(0.999_999_9) == .ok(try duration(0, 999_999_881)))
    #expect(f32(Float(bitPattern: 1)) == .ok(.ZERO))
    #expect(f32(1.5e-9) == .ok(try duration(0, 2)))
    #expect(panicMessage { () throws(Panic) in _ = try RustDuration.fromSecsF64(.nan) } == "cannot convert float seconds to Duration: value is either too big or NaN")
}

@Test(.stdLocations) func aDurationInSecondsIsRoundedAsRustRoundsIt() throws {
    #expect(try duration(.max, 999_999_999).asSecsF32() == 18446744073709551616)
    #expect(try duration(16_777_217, 999_999_999).asSecsF32() == 16_777_216)
    #expect(try duration(0, 999_999_999).asSecsF32() == 1)
    #expect(try duration(2, 700_000_000).asSecsF64() == 2.7)
    #expect(try duration(2, 700_000_000).divDurationF64(duration(5, 400_000_000)) == 0.5)
    #expect(try duration(2, 700_000_000).mulF64(3.14) == duration(8, 478_000_000))
    #expect(try duration(2, 700_000_000).divF64(3.14) == duration(0, 859_872_611))
}

@Test(.stdLocations) func durationArithmeticStopsWhereRustsDoes() throws {
    #expect(try duration(0, 500_000_001).checkedMul(2) == duration(1, 2))
    #expect(try duration(.max - 1, 0).checkedMul(2) == nil)
    #expect(try duration(1, 0).checkedDiv(3) == duration(0, 333_333_333))
    #expect(try duration(100, 400_000_000).absDiff(duration(110, 0)) == duration(9, 600_000_000))
    #expect(RustDuration.SECOND.saturatingAdd(.MAX) == .MAX)
    #expect(RustDuration.NANOSECOND.saturatingSub(try duration(0, 2)) == .ZERO)
    #expect(RustDuration.fromMicros(9_876_543_210) == (try duration(9876, 543_210_000)))
    #expect(panicMessage { () throws(Panic) in _ = try RustDuration.Sub.sub(.NANOSECOND, .SECOND, at: testPanicLocation) } == "subtracting durations should not be negative")
    #expect(panicMessage { () throws(Panic) in _ = try RustDuration.Div.div(.SECOND, 0, at: testPanicLocation) } == "divisor should not be zero")
    #expect(panicMessage { () throws(Panic) in _ = try RustDuration.new(.max, 1_000_000_000) } == "adding carry-over seconds from nanoseconds should not exceed u64::MAX")
}

@Test(.stdLocations) func aSumOfDurationsPanicsOnlyWhereItsSecondsOverflow() throws {
    let parts = [RustDuration.MAX, RustDuration.NANOSECOND]
    var taken = 0
    let message = panicMessage { () throws(Panic) in
        _ = try RustDuration.summed { () throws(Panic) in
            defer { taken += 1 }
            return taken < parts.count ? parts[taken] : nil
        }
    }
    // The nanoseconds carry into the seconds once every duration is taken.
    #expect(message == "sum over duration iterator should not overflow u64::MAX")
    #expect(taken == 3)
    var index = 0
    let total = try RustDuration.summed { () throws(Panic) in
        defer { index += 1 }
        return index < 3 ? RustDuration(secs: 1, nanos: 600_000_000) : nil
    }
    #expect(total == (try duration(4, 800_000_000)))
}

@Test(.stdLocations) func pointsInTimeMoveAsRustsTimespecDoes() throws {
    let start = Timespec(seconds: 5, nanos: 100)
    #expect(start.subtracting(try duration(10, 200)) == Timespec(seconds: -6, nanos: 999_999_900))
    #expect(Timespec(seconds: .min, nanos: 0).subtracting(.NANOSECOND) == nil)
    #expect(Timespec(seconds: .max, nanos: 999_999_999).adding(.NANOSECOND) == nil)
    #expect(Timespec(seconds: -1, nanos: 0).adding(.MAX) == nil)
    #expect(Timespec(seconds: .min, nanos: 0).adding(RustDuration(secs: .max, nanos: 0)) == Timespec(seconds: .max, nanos: 0))
    #expect(start.since(Timespec(seconds: 6, nanos: 0)) == .err(try duration(0, 999_999_900)))
    let earlier = Instant(time: start)
    let later = try Instant.Add.add(earlier, .SECOND, at: testPanicLocation)
    #expect(try Instant.SubInstant.sub(later, earlier, at: testPanicLocation) == .SECOND)
    #expect(earlier.durationSince(later) == .ZERO)
    #expect(panicMessage { () throws(Panic) in _ = try SystemTime.Add.add(SystemTime(time: Timespec(seconds: .max, nanos: 0)), .SECOND, at: testPanicLocation) } == "overflow when adding duration to `SystemTime`")
}
