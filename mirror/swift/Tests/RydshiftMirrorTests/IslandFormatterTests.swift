import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func islandFormattersCrossAsTheirOptions() async throws {
    #expect(islandHexOf(try islandEncoded(Island.formatter, Formatter(ByteSink()))) == "20000000" + "00000000000000")
    let formatter = Formatter(ByteSink())
    formatter.fill = "*"
    formatter.align = .center
    formatter.signPlus = true
    formatter.alternate = true
    formatter.zeroPad = true
    formatter.width = 5
    formatter.precision = 0x0102
    formatter.debugHex = .upper
    #expect(
        islandHexOf(try islandEncoded(Island.formatter, formatter))
            == "2a000000" + "03" + "01" + "01" + "01" + "010500" + "010201" + "02")
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            let wide = Formatter(ByteSink())
            wide.width = 70_000
            _ = try islandEncoded(Island.formatter, wide)
        }
        #expect(endedWith(ended, "a width or a precision of 70000 is more than a formatter can be told"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(Island.formatter, [])
        }
        #expect(endedWith(ended, "a formatter lent to an island does not come back from it"))
    }
}

@Test(.stdLocations) func islandFormattedTextIsWrittenWhereTheFormatterWrites() throws {
    let sink = ByteSink()
    try Island.formatted(Formatter(sink), str("value"))
    #expect(sink.bytes == Array("value".utf8))
    // Inside `{:#?}` each line is indented as a nested value's.
    let padded = ByteSink()
    try Island.formatted(Formatter(PadAdapter(padded)), str("x {\n    y\n}"))
    #expect(Swift.String(decoding: padded.bytes, as: UTF8.self) == "    x {\n        y\n    }")
}
