import Testing

@testable import RydshiftMirror

/// What Rust's `with` panics with once the key's value is destroyed.
private let accessPanic = "cannot access a Thread Local Storage value during or after destruction: AccessError"

/// The message of `panic`, as text.
private func localKeyDropText(_ panic: Panic) -> Swift.String {
    Swift.String(decoding: panic.message, as: UTF8.self)
}

/// What the destructors saw, in order.
private final class LocalKeyDropTestLog: @unchecked Sendable {
    // Shared across threads safely: the entries are read and written under the monitor.
    private let monitor = Monitor()
    private var seen: [Swift.String] = []

    func add(_ entry: Swift.String) {
        monitor.locked { seen.append(entry) }
    }

    var entries: [Swift.String] { monitor.locked { seen } }
}

/// Where a key's own initializer finds the key, and how many values it has made.
private final class LocalKeyDropTestHolder: @unchecked Sendable {
    // Shared across threads safely: written before the one thread that reads it starts.
    var key: LocalKey<UInt32>?
    var made: UInt32 = 0
}

@Test(.stdLocations) func aThreadDropsItsValuesLastMadeFirstBeforeItsJoinReturns() throws {
    let log = LocalKeyDropTestLog()
    let first = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 1 },
        drop: { (value: UInt32) throws(Panic) in log.add("drop \(value)") })
    let second = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 2 },
        drop: { (value: UInt32) throws(Panic) in log.add("drop \(value)") })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try first.with { (value: UInt32) throws(Panic) in log.add("made \(value)") }
            try second.with { (value: UInt32) throws(Panic) in log.add("made \(value)") }
            return 0
        }, drop: nil)
    handle.join()
    log.add("joined")
    #expect(log.entries == ["made 1", "made 2", "drop 2", "drop 1", "joined"])
}

@Test(.stdLocations) func aDestructorFindsAKeyDroppedBeforeItDestroyed() throws {
    let log = LocalKeyDropTestLog()
    let gone = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 1 },
        drop: { (_: UInt32) throws(Panic) in log.add("drop gone") })
    let early = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 2 },
        drop: { (_: UInt32) throws(Panic) in
            let reached = try gone.tryWith { (value: UInt32) throws(Panic) -> UInt32 in value }
            log.add(reached.isOk ? "gone reached" : "gone destroyed")
        })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try early.with { (_: UInt32) throws(Panic) in }
            try gone.with { (_: UInt32) throws(Panic) in }
            return 0
        }, drop: nil)
    handle.join()
    #expect(log.entries == ["drop gone", "gone destroyed"])
}

@Test(.stdLocations) func aValueADestructorMakesIsDroppedAfterIt() throws {
    let log = LocalKeyDropTestLog()
    let late = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in
            log.add("make late")
            return 3
        },
        drop: { (_: UInt32) throws(Panic) in log.add("drop late") })
    let maker = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 4 },
        drop: { (_: UInt32) throws(Panic) in
            log.add("drop maker")
            try late.with { (_: UInt32) throws(Panic) in log.add("late reached") }
        })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try maker.with { (_: UInt32) throws(Panic) in }
            return 0
        }, drop: nil)
    handle.join()
    #expect(log.entries == ["drop maker", "make late", "late reached", "drop late"])
}

@Test(.stdLocations) func anInitializerThatReadsItsKeyDropsTheValueItReplaces() throws {
    let log = LocalKeyDropTestLog()
    let holder = LocalKeyDropTestHolder()
    let key = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in
            holder.made += 1
            let made = holder.made
            if made == 1, let inner = holder.key {
                try inner.with { (value: UInt32) throws(Panic) in log.add("inner \(value)") }
            }
            return made
        },
        drop: { (value: UInt32) throws(Panic) in log.add("drop \(value)") })
    holder.key = key
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try key.with { (value: UInt32) throws(Panic) -> UInt32 in value }
        }, drop: nil)
    #expect(handle.join().okValue == 1)
    #expect(log.entries == ["inner 2", "drop 2", "drop 1"])
}

@Test(.stdLocations) func aKeyItsThreadDestroyedPanicsWhereItIsRead() throws {
    let key = LocalKey<UInt32>(
        { () throws(Panic) -> UInt32 in 5 },
        drop: { (_: UInt32) throws(Panic) in })
    let plain = LocalKey<UInt32>({ () throws(Panic) -> UInt32 in 6 })
    let handle = try Threads.spawn(
        { () throws(Panic) -> Swift.String in
            try key.with { (_: UInt32) throws(Panic) in }
            try plain.with { (_: UInt32) throws(Panic) in }
            ThreadState.current.dropLocals(.threadExit)
            let tried = try key.tryWith { (value: UInt32) throws(Panic) -> UInt32 in value }
            let kept = try plain.with { (value: UInt32) throws(Panic) -> UInt32 in value }
            do throws(Panic) {
                try key.with { (_: UInt32) throws(Panic) in }
            } catch let panic {
                return "\(tried.isOk) \(kept) \(localKeyDropText(panic))"
            }
            return "no panic"
        }, drop: nil)
    #expect(handle.join().okValue == "false 6 \(accessPanic)")
}

@Test(.stdLocations) func aDestroyedKeyDropsWhatItIsHanded() throws {
    let log = LocalKeyDropTestLog()
    let key = LocalKey<Cell<UInt32>>(
        { () throws(Panic) -> Cell<UInt32> in Cell(1) },
        drop: { (cell: Cell<UInt32>) throws(Panic) in
            log.add("drop \(cell.get()) panicking \(Panics.panicking)")
        })
    let handle = try Threads.spawn(
        { () throws(Panic) -> [Swift.String] in
            try key.with { (_: Cell<UInt32>) throws(Panic) in }
            ThreadState.current.dropLocals(.threadExit)
            var messages: [Swift.String] = []
            do throws(Panic) {
                _ = try key.replace(2)
            } catch let panic {
                messages.append(localKeyDropText(panic))
            }
            do throws(Panic) {
                try key.set(3)
            } catch let panic {
                messages.append(localKeyDropText(panic))
            }
            return messages
        }, drop: nil)
    #expect(handle.join().okValue == [accessPanic, accessPanic])
    #expect(log.entries == ["drop 1 panicking false", "drop 2 panicking false", "drop 3 panicking true"])
}

@Test(.stdLocations) func aCellKeySetDropsTheValueItHeld() throws {
    let log = LocalKeyDropTestLog()
    let key = LocalKey<Cell<UInt32>>(
        { () throws(Panic) -> Cell<UInt32> in Cell(1) },
        drop: { (cell: Cell<UInt32>) throws(Panic) in log.add("drop \(cell.get())") })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try key.set(7)
            try key.set(8)
            return try key.get()
        }, drop: nil)
    #expect(handle.join().okValue == 8)
    #expect(log.entries == ["drop 7", "drop 8"])
}
