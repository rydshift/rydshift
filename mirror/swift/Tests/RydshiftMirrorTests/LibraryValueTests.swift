import Testing

@testable import RydshiftMirror

/// The values a test's glue dropped, in order.
private final class ReleasedValues {
    var values: [Int32] = []

    func release(_ value: Int32) throws(Panic) {
        values.append(value)
        if value < 0 { try Panics.raise("drop of \(value)", at: testPanicLocation) }
    }
}

@Test(.stdLocations) func textEscapesAsEachCharactersDebugEscapeFlattened() throws {
    let escaped = str("a\n").escapeDebug()
    #expect(try hinted(escaped) == [0, nil])
    _ = try escaped.next()
    _ = try escaped.next()
    #expect(try hinted(escaped) == [1, 1])
    let quoted = try taken(str("'\"é\u{301}").escapeDebug())
    #expect(Swift.String(Swift.String.UnicodeScalarView(quoted)) == "\\'\\\"é\\u{301}")
    #expect(try hinted(str("").escapeDebug()) == [0, 0])
}

@Test(.stdLocations) func bytesThatAreNoTextAreReplacedRunByRun() throws {
    let lossy = try RustString.fromUtf8Lossy(ArraySlice<UInt8>([0x61, 0xFF, 0x62, 0xE2, 0x82]))
    #expect(lossy.isOwned)
    #expect(plain(lossy.ownedValue) == "a\u{FFFD}b\u{FFFD}")
    #expect(lossy.ownedValue.len == 8)
    let clean = try RustString.fromUtf8Lossy(ArraySlice("clean".utf8))
    #expect(clean.isBorrowed)
    #expect(Swift.String(decoding: clean.borrowedValue.bytes, as: UTF8.self) == "clean")
    #expect(plain(try RustString.fromUtf8Lossy(ArraySlice<UInt8>([0xF0, 0x9F, 0x98, 0x80, 0xC0, 0x80])).ownedValue) == "😀\u{FFFD}\u{FFFD}")
    guard case .ok(let parsed) = RustString.fromStr(str("words")) else {
        Issue.record("a string parsed from text failed")
        return
    }
    #expect(plain(parsed) == "words")
}

@Test(.stdLocations) func aResultLendsThePlaceOfWhatItHolds() throws {
    var held = RustResult<Int32, Int32>.ok(1)
    let place = MutRef(get: { held }, set: { (written: RustResult<Int32, Int32>) in held = written })
    guard case .ok(let value) = place.asMut() else {
        Issue.record("an `Ok` lent an error")
        return
    }
    value.value = 5
    #expect(held == .ok(5))
    held = .err(2)
    guard case .err(let error) = place.asMut() else {
        Issue.record("an `Err` lent a value")
        return
    }
    error.value = 7
    #expect(held == .err(7))
}

@Test(.stdLocations) func optionsAndResultsLendRuntimeObjectsAsTheObjects() throws {
    var optional: Vec<Int32>? = Vec(elements: [1])
    let optionPlace = MutRef(get: { optional }, set: { (written: Vec<Int32>?) in optional = written })
    let length = try optionPlace.mapPayload { (payload: MutRef<Vec<Int32>>) throws(Panic) in
        try payload.value.push(2)
        return payload.value.len
    }
    #expect(length == 2)
    #expect(optional?.elements == [1, 2])

    var result: RustResult<Vec<Int32>, Int32> = .ok(Vec(elements: [3]))
    let resultPlace = MutRef(
        get: { result },
        set: { (written: RustResult<Vec<Int32>, Int32>) in result = written })
    guard case .ok(let vector) = resultPlace.asMutOkObject() else {
        Issue.record("an `Ok` runtime object lent an error")
        return
    }
    try vector.push(4)
    #expect(result.okValue.elements == [3, 4])

    var failed: RustResult<Int32, Vec<Int32>> = .err(Vec(elements: [5]))
    let failedPlace = MutRef(
        get: { failed },
        set: { (written: RustResult<Int32, Vec<Int32>>) in failed = written })
    guard case .err(let vector) = failedPlace.asMutErrObject() else {
        Issue.record("an `Err` runtime object lent a value")
        return
    }
    try vector.push(6)
    #expect(failed.errValue.elements == [5, 6])
}

@Test(.stdLocations) func aReadyResultIsMappedAndAnythingElseKept() throws {
    let succeeded = Poll<RustResult<UInt8, Int32>>.ready(.ok(4))
    #expect(try succeeded.mapOk { (value: UInt8) throws(Panic) in value + 1 }.readyValue == .ok(5))
    #expect(try succeeded.mapErr { (error: Int32) throws(Panic) in error * 2 }.readyValue == .ok(4))
    let failed = Poll<RustResult<UInt8, Int32>>.ready(.err(3))
    #expect(try failed.mapErr { (error: Int32) throws(Panic) in error * 2 }.readyValue == .err(6))
    #expect(try Poll<RustResult<UInt8, Int32>>.pending.mapOk { (value: UInt8) throws(Panic) in value }.isPending)
    let item = Poll<RustResult<UInt8, Int32>?>.ready(.ok(7))
    #expect(try item.mapSomeOk { (value: UInt8) throws(Panic) in UInt32(value) * 3 }.readyValue == .ok(21))
    let ended = Poll<RustResult<UInt8, Int32>?>.ready(nil)
    #expect(try ended.mapSomeErr { (error: Int32) throws(Panic) in error }.readyValue == nil)
}

@Test(.stdLocations) func aChoiceDropsTheValueItDoesNotChoose() throws {
    let released = ReleasedValues()
    let release = { (value: Int32) throws(Panic) in try released.release(value) }
    let key = { (value: Int32) throws(Panic) -> Int32 in -value }
    let chosen = try Cmp.maxByKey(2, 8, key, Integer<Int32>.PartialOrd.self, release)
    #expect(chosen == 2 && released.values == [8])
    let least = try Cmp.minBy(4, 4, { (_: Int32, _: Int32) throws(Panic) in Ordering.Equal }, release)
    #expect(least == 4 && released.values == [8, 4])
    released.values = []
    let panicking = { (value: Int32) throws(Panic) -> Int32 in
        if value == 1 { try Panics.raise("key of 1", at: testPanicLocation) }
        return value
    }
    #expect(
        panicMessage { () throws(Panic) in
            _ = try Cmp.maxByKey(1, 3, panicking, Integer<Int32>.PartialOrd.self, release)
        } == "key of 1")
    #expect(released.values == [3, 1])
}

@Test(.stdLocations) func aVectorResizedWithAClosurePushesWhatItGivesOrDropsItsTail() throws {
    let released = ReleasedValues()
    let release = { (value: Int32) throws(Panic) in try released.release(value) }
    let vector = Vec<Int32>(elements: [1, 2, 3])
    var made: Int32 = 10
    try vector.resizeWith(5, { () throws(Panic) -> Int32 in
        made += 1
        return made
    }, release)
    #expect(vector.elements == [1, 2, 3, 11, 12] && released.values.isEmpty)
    try vector.resizeWith(2, { () throws(Panic) -> Int32 in 0 }, release)
    #expect(vector.elements == [1, 2] && released.values == [3, 11, 12])
    let failing = Vec<Int32>(elements: [1])
    #expect(
        panicMessage { () throws(Panic) in
            try failing.resizeWith(4, { () throws(Panic) -> Int32 in
                if failing.elements.count == 2 { try Panics.raise("made", at: testPanicLocation) }
                return 5
            })
        } == "made")
    #expect(failing.elements == [1, 5])
}

@Test(.stdLocations) func anExitCodeAndAManuallyDroppedValueAreWrittenAsTheirDerivesDo() throws {
    #expect(try debugged(ExitCode.SUCCESS, ExitCode.Debug.self) == "ExitCode(unix_exit_status(0))")
    #expect(try debugged(ExitCode.from(42), ExitCode.Debug.self) == "ExitCode(unix_exit_status(42))")
    #expect(try ExitCode.PartialEq.eq(ExitCode.FAILURE, ExitCode.from(1), at: testPanicLocation))
    #expect(
        try debugged(5, ManuallyDrop<Int32>.Debug<Integer<Int32>.Debug>.self) == "ManuallyDrop { value: 5 }")
}
