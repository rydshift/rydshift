import RydshiftMirror
import Testing

let testPanicLocation = Location(file: "runtime-test.swift", line: 11, column: 13)

/// The panic `body` raises, if it raises one.
func raised(_ body: () throws(Panic) -> Void) -> Panic? {
    do throws(Panic) {
        try body()
        return nil
    } catch let panic {
        return panic
    }
}

/// Every standard-library site at `testPanicLocation`, set once for the process.
private let testStdLocations: Void = {
    StdLocations.set(testStdLocationsTable())
}()

/// Sets the standard-library locations before each test runs, as a program's entry does before
/// its `main`: tests run in parallel, so none may rely on another having set them.
struct StdLocationsSet: TestTrait, TestScoping {
    func provideScope(
        for test: Test, testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        _ = testStdLocations
        try await function()
    }
}

extension Trait where Self == StdLocationsSet {
    static var stdLocations: Self { Self() }
}
