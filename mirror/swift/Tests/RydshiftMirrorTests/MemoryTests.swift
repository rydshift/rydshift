import Testing
@testable import RydshiftMirror

@Test func memoryPlaces() throws {
    var left: Int32 = 1
    var right: Int32 = 2
    Memory.swap(&left, &right)
    #expect(left == 2)
    #expect(right == 1)
    #expect(Memory.replace(&left, 7) == 2)
    #expect(left == 7)
    #expect(try Memory.take(&left, Integer<Int32>.Default.self) == 7)
    #expect(left == 0)
}
