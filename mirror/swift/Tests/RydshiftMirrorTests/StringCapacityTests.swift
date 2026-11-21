import Testing
@testable import RydshiftMirror

@Test func stringCapacityGrowsLikeRawVecBytes() throws {
    let string = RustString()
    #expect(string.capacity == 0)
    try string.push("a")
    #expect(string.capacity == 8)
    for _ in 0..<7 { try string.push("a") }
    #expect(string.capacity == 8)
    try string.push("a")
    #expect(string.capacity == 16)
    try string.push("🦀")
    #expect(string.capacity == 16)
    try string.pushStr(Str("abcd"))
    #expect(string.capacity == 32)
}

@Test func stringCapacityReservesShrinksAndMoves() throws {
    let string = try RustString.withCapacity(3)
    #expect(string.capacity == 3)
    try string.reserve(10)
    #expect(string.capacity == 10)
    try string.pushStr(Str("abc"))
    try string.reserveExact(20)
    #expect(string.capacity == 23)
    string.shrinkTo(10)
    #expect(string.capacity == 10)
    string.shrinkToFit()
    #expect(string.capacity == 3)
    #expect(string.intoBytes().capacity == 3)
}

@Test func anArrayOfStrsReservesForAllOfThemAtOnce() throws {
    let pieces = try RustString.withCapacity(3)
    try pieces.extendStrArray([Str("abcd"), Str("efghijklm"), Str("n")])
    #expect(pieces.capacity == 14)
    #expect(pieces.bytes == Array("abcdefghijklmn".utf8))
}
