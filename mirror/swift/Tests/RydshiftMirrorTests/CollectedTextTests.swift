import Testing

@testable import RydshiftMirror

/// Text that spans the whole of an array, whose storage `Array` of it would share.
private func whole(_ text: Swift.String) -> Str {
    Str(bytes: Array(text.utf8)[...])
}

private typealias TextCow = Cow<Str, RustString>

@Test(.stdLocations) func cowsGatheredIntoAnOptionStopAtTheFirstNone() throws {
    var pulled = 0
    let stopped = Elements<TextCow?>([.Borrowed(Str("ab")), nil, .Borrowed(Str("cd"))], .sequential)
        .inspect { (_: TextCow?) throws(Panic) in pulled += 1 }
    #expect(try stopped.collectOptionString() == nil)
    #expect(pulled == 2)
    let gathered = try Elements<TextCow?>([.Borrowed(Str("ab")), .Owned(RustString(Str("cd")))], .sequential)
        .collectOptionString()
    #expect(gathered?.bytes == Array("abcd".utf8))
}

@Test(.stdLocations) func cowsGatheredIntoAResultStopAtTheFirstErr() throws {
    var pulled = 0
    let stopped = Elements<RustResult<TextCow, UInt8>>([.ok(.Borrowed(Str("ab"))), .err(3), .ok(.Borrowed(Str("cd")))], .sequential)
        .inspect { (_: RustResult<TextCow, UInt8>) throws(Panic) in pulled += 1 }
    guard case .err(let failure) = try stopped.collectResultString() else {
        Issue.record("a gathering past an `Err` was not that `Err`")
        return
    }
    #expect(failure == 3)
    #expect(pulled == 2)
    let gathered = try Elements<RustResult<TextCow, UInt8>>([.ok(.Borrowed(Str("ab"))), .ok(.Borrowed(Str("cd")))], .sequential)
        .collectResultString()
    guard case .ok(let text) = gathered else {
        Issue.record("a gathering of `Ok`s failed")
        return
    }
    #expect(text.bytes == Array("abcd".utf8))
}

@Test(.stdLocations) func anOwnedCowGatheredKeepsItsString() throws {
    let owned = try RustString.withCapacity(16)
    try owned.pushStr(Str("ab"))
    let gathered = try Elements<RustResult<TextCow, UInt8>>([.ok(.Owned(owned))], .sequential).collectResultString()
    guard case .ok(let text) = gathered else {
        Issue.record("a gathering of an `Ok` failed")
        return
    }
    #expect(text === owned)
    #expect(text.cap == 16)
    let borrowed = try Elements<TextCow?>([.Borrowed(Str("abc"))], .sequential).collectOptionString()
    #expect(borrowed?.cap == 3)
}

@Test(.stdLocations) func boxesGatheredStopAtTheFirstNoneOrErr() throws {
    let stopped = try Elements<Box<Str>?>([Box(Str("ab")), nil, Box(Str("cd"))], .sequential).collectOptionString()
    #expect(stopped == nil)
    let gathered = try Elements<Box<Str>?>([Box(Str("ab")), Box(Str("cd"))], .sequential).collectOptionString()
    #expect(gathered?.bytes == Array("abcd".utf8))
    let failed = try Elements<RustResult<Box<Str>, UInt8>>([.ok(Box(Str("ab"))), .err(2)], .sequential).collectResultString()
    guard case .err(let failure) = failed else {
        Issue.record("a gathering past an `Err` was not that `Err`")
        return
    }
    #expect(failure == 2)
}

@Test(.stdLocations) func aBorrowedFirstCowGatheredWhereTextIsPlacedHasStorageOfItsOwn() throws {
    let text = whole("placed")
    let start = try #require(text.placedAt)
    let shared = try Elements<TextCow?>([.Borrowed(text)], .sequential).collectOptionString()
    #expect(shared?.str.placedAt == start)
    let placed = try Elements<TextCow?>([.Borrowed(text)], .sequential).collectOptionPlacedString()
    #expect(placed?.str == text)
    #expect(placed?.cap == 6)
    #expect(try #require(placed?.str.placedAt) != start)
    let result = try Elements<RustResult<TextCow, UInt8>>([.ok(.Borrowed(text))], .sequential).collectResultPlacedString()
    guard case .ok(let made) = result else {
        Issue.record("a gathering of an `Ok` failed")
        return
    }
    #expect(try #require(made.str.placedAt) != start)
    #expect(try Elements<TextCow?>([.Borrowed(text), nil], .sequential).collectOptionPlacedString() == nil)
}
