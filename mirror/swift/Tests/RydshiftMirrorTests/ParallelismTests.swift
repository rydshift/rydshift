import Testing

@testable import RydshiftMirror

/// What `write` writes into a formatter of `width`, where one is asked for, as text.
private func ioErrorText(
    width: Int? = nil, _ write: (Formatter) throws(Panic) -> FmtResult
) throws -> Swift.String {
    let sink = ByteSink()
    let formatter = Formatter(sink)
    formatter.width = width
    _ = try write(formatter)
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

@Test(.stdLocations) func anErrorOfTheLibrarysOwnIsWrittenAsRustsReprWritesIt() throws {
    let unknown = IoError.unknownThreadCount
    #expect(
        try ioErrorText { (formatter: Formatter) throws(Panic) in try IoError.Debug.fmt(unknown, formatter) }
            == "Error { kind: NotFound, message: \"the number of hardware threads is not known for the target platform\" }"
    )
    #expect(
        try ioErrorText { (formatter: Formatter) throws(Panic) in try IoError.Display.fmt(unknown, formatter) }
            == "the number of hardware threads is not known for the target platform"
    )
}

@Test(.stdLocations) func anErrorOfTheLibrarysOwnIsPaddedAsItsMessage() throws {
    let short = IoError(kind: "Other", message: "short")
    #expect(
        try ioErrorText(width: 8) { (formatter: Formatter) throws(Panic) in
            try IoError.Display.fmt(short, formatter)
        } == "short   "
    )
}

@Test(.stdLocations) func anErrorOfTheSystemsIsWrittenAsItsCode() throws {
    let refused = IoError(code: 35)
    let written = try ioErrorText { (formatter: Formatter) throws(Panic) in
        try IoError.Debug.fmt(refused, formatter)
    }
    #expect(written.hasPrefix("Os { code: 35, kind: "))
    let displayed = try ioErrorText { (formatter: Formatter) throws(Panic) in
        try IoError.Display.fmt(refused, formatter)
    }
    #expect(displayed.hasSuffix(" (os error 35)"))
}

#if canImport(Darwin)
    @Test(.stdLocations) func theSystemCountsAtLeastOneProcessor() {
        guard case .ok(let count) = Threads.availableParallelism() else {
            Issue.record("the system counts no processor")
            return
        }
        #expect(count > 0)
    }
#endif

@Test(.stdLocations) func theMainThreadsNumberIsTheFirst() {
    #expect(ThreadId.main.asU64() == 1)
}
