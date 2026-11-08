import Testing

@testable import RydshiftMirror

/// What a conversion's error dropped, in order.
final class DroppedErrors {
    var dropped: [Int32] = []
}

/// `TryFrom<i32>` of a type of the program's whose error has a destructor, which records it.
enum RecordingTryFrom: TryFromWitness {
    typealias Value = UInt8
    typealias Source = Int32
    typealias Error = Int32

    nonisolated(unsafe) static var record = DroppedErrors()

    static func tryFrom(_ value: Int32) throws(Panic) -> RustResult<UInt8, Int32> {
        value >= 0 && value <= 255 ? .ok(UInt8(value)) : .err(value)
    }

    static func _dropError(_ error: Int32) throws(Panic) {
        record.dropped.append(error)
    }
}

/// `value.try_into().ok()` as generic code over `T: TryInto<u8>` runs it: the error it gives up is
/// dropped through the witness.
func triedOk<Witness: TryIntoWitness>(_ value: Witness.Value, _ witness: Witness.Type)
    throws(Panic) -> Witness.Target?
{
    let tried = try Witness.tryInto(value)
    if tried.isOk { return tried.okValue }
    try Witness._dropError(tried.errValue)
    return nil
}

@Test(.stdLocations) func aTryIntoByTryFromDropsItsErrorAsTheTryFromDoes() throws {
    RecordingTryFrom.record = DroppedErrors()
    #expect(try triedOk(7, TryIntoByTryFrom<RecordingTryFrom>.self) == 7)
    #expect(try triedOk(300, TryIntoByTryFrom<RecordingTryFrom>.self) == nil)
    #expect(RecordingTryFrom.record.dropped == [300])
}

@Test(.stdLocations) func anErrorOfTheStandardLibrarysDropsNothing() throws {
    #expect(try triedOk(300, TryIntoByTryFrom<IntegerTryFrom<Int32, UInt8>>.self) == nil)
    try Integer<Int32>.FromStr._dropErr(ParseIntError(.invalidDigit))
}

@Test(.stdLocations) func anOwningKeepsTheFunctionItCalls() throws {
    let owning = RydshiftMirror.Owning<Int32, Int32>({ (value: Int32) throws(Panic) -> Int32 in value + 1 }, drop: nil)
    let made = RydshiftMirror.Owning<Int32, Int32>(owning.function, drop: nil)
    #expect(try made.call(4) == 5)
}

@Test(.stdLocations) func anOwningCanReplaceTheFunctionItCalls() throws {
    let owning = RydshiftMirror.Owning<Int32>({ () throws(Panic) -> Int32 in 1 }, drop: nil)
    owning.function = { () throws(Panic) -> Int32 in 2 }
    #expect(try owning.call() == 2)
}
