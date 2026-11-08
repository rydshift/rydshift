import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func locationAccessorsGiveTheirFields() {
    let location = Location(file: "wide/location.rs", line: 23, column: 7)
    #expect(Array(location.file().bytes) == Array("wide/location.rs".utf8))
    #expect(location.line() == 23)
    #expect(location.column() == 7)
}

@Test(.stdLocations) func defaultPanicReportIncludesThreadAndLocation() {
    let location = Location(file: "fixture.rs", line: 5, column: 9)
    let panic = Panic("message", at: location)
    let report = Panics.report(panic, at: location, Array("worker".utf8), 42)
    #expect(Swift.String(decoding: report, as: UTF8.self)
        == "\nthread 'worker' (42) panicked at fixture.rs:5:9:\nmessage\n")
}

@Test(.stdLocations) func panicFileReportHasLocationThenMessage() {
    let location = Location(file: "fixture.rs", line: 5, column: 9)
    let panic = Panic("message", at: location)
    let report = Panics.locationText(location) + [0x0A] + panic.message
    #expect(Swift.String(decoding: report, as: UTF8.self) == "fixture.rs:5:9\nmessage")
}

// Where the library's own code calls a closure is a location no oracle gives: a closure that
// reads it ends the process rather than report another.
@Test(.stdLocations) func theLibrarysCallSiteEndsTheProcessWhereItIsRead() async {
    await #expect(processExitsWith: .failure) {
        _ = Location.libraryCall.line()
    }
    await #expect(processExitsWith: .failure) {
        _ = Panics.locationText(Location.libraryCall)
    }
}
