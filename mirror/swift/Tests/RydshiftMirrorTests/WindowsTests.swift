import Testing

@testable import RydshiftMirror

/// A window as an array Swift compares.
func listed(_ window: ArraySlice<Int32>) -> [Int32] {
    Array(window)
}

/// Each window as an array Swift compares.
func windowed(_ windows: [ArraySlice<Int32>]) -> [[Int32]] {
    windows.map(listed)
}

@Test func windowsStepOneElementAtATime() throws {
    let values: ArraySlice<Int32> = [1, 2, 3, 4]
    #expect(windowed(try taken(try Slices<Int32>.windows(values, 2))) == [[1, 2], [2, 3], [3, 4]])
    #expect(try hinted(try Slices<Int32>.windows(values, 2)) == [3, 3])
    #expect(try hinted(try Slices<Int32>.windows(values, 5)) == [0, 0])
    #expect(try Slices<Int32>.windows(values, 3).count() == 2)
    #expect(try Slices<Int32>.windows(values, 3).last().map(listed) == [2, 3, 4])
    #expect(panicMessage { () throws(Panic) in _ = try Slices<Int32>.windows(values, 0) } == "window size must be non-zero")
}

@Test func windowsAreReachedByPositionFromEitherEnd() throws {
    let values: ArraySlice<Int32> = [1, 2, 3, 4, 5]
    let windows = try Slices<Int32>.windows(values, 2)
    #expect(try windows.nth(1).map(listed) == [2, 3])
    #expect(try windows.nextBack().map(listed) == [4, 5])
    #expect(try windows.nthBack(1) == nil)
    #expect(try windows.next() == nil)
    let rest = try Slices<Int32>.windows(values[1...], 2)
    #expect(listed(try rest.item(at: 1)) == [3, 4])
    #expect(try rest.nth(9) == nil)
    #expect(try rest.next() == nil)
}
