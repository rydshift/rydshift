import Testing

@testable import RydshiftMirror

/// What the drops of a test saw, in order.
private final class LibraryDropTestLog: @unchecked Sendable {
    // Shared across threads safely: the entries are read and written under the monitor.
    private let monitor = Monitor()
    private var seen: [Swift.String] = []

    func add(_ entry: Swift.String) {
        monitor.locked { seen.append(entry) }
    }

    var entries: [Swift.String] { monitor.locked { seen } }
}

/// A witness that clones a string by copying it.
private enum LoggedClone: CloneWitness {
    typealias Value = Swift.String

    static func clone(_ value: Swift.String, at location: Location) throws(Panic) -> Swift.String {
        value
    }
}

@Test(.stdLocations) func repeatDropsItsValueAsItDrops() throws {
    let log = LibraryDropTestLog()
    let repeated = Iter<Swift.String>.repeat("held", LoggedClone.self)
        .dropping { (value: Swift.String) throws(Panic) in log.add("drop \(value)") }
    #expect(try repeated.next() == "held")
    #expect(log.entries.isEmpty)
    try repeated.drop()
    #expect(log.entries == ["drop held"])
}

@Test(.stdLocations) func repeatNDropsItsValueAtOnceWhereItRepeatsItNoTimes() throws {
    let log = LibraryDropTestLog()
    let none = try Iter<Swift.String>.repeatN("none", 0, LoggedClone.self) { (value: Swift.String) throws(Panic) in
        log.add("drop \(value)")
    }
    #expect(log.entries == ["drop none"])
    try none.drop()
    #expect(log.entries == ["drop none"])
}

@Test(.stdLocations) func repeatNDropsWhatItHoldsAsItDropsOrIsCountedOrSkippedPast() throws {
    let log = LibraryDropTestLog()
    let drop = { (value: Swift.String) throws(Panic) in log.add("drop \(value)") }
    let partly = try Iter<Swift.String>.repeatN("partly", 3, LoggedClone.self, dropping: drop)
    #expect(try partly.next() == "partly")
    try partly.drop()
    let counted = try Iter<Swift.String>.repeatN("counted", 3, LoggedClone.self, dropping: drop)
    #expect(try counted.count() == 3)
    let skipped = try Iter<Swift.String>.repeatN("skipped", 2, LoggedClone.self, dropping: drop)
    #expect(try skipped.advanceBy(5) == 3)
    try skipped.drop()
    #expect(log.entries == ["drop partly", "drop counted", "drop skipped"])
}

@Test(.stdLocations) func aSetOfAConstantKeyDropsTheValueItReplaces() throws {
    let log = LibraryDropTestLog()
    let key = LocalKey<Cell<Swift.String>>(
        constant: { () throws(Panic) -> Cell<Swift.String> in Cell("first") },
        drop: { (cell: Cell<Swift.String>) throws(Panic) in log.add("drop \(cell.get())") })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try key.set("second")
            log.add("set")
            return 0
        }, drop: nil)
    handle.join()
    #expect(log.entries == ["drop first", "set", "drop second"])
}

@Test(.stdLocations) func aSetOfALazyKeyStandsInForItsInitializer() throws {
    let log = LibraryDropTestLog()
    let key = LocalKey<Cell<Swift.String>>(
        { () throws(Panic) -> Cell<Swift.String> in Cell("first") },
        drop: { (cell: Cell<Swift.String>) throws(Panic) in log.add("drop \(cell.get())") })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try key.set("second")
            log.add("set")
            return 0
        }, drop: nil)
    handle.join()
    #expect(log.entries == ["set", "drop second"])
}
