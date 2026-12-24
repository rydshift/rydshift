import Testing

@testable import RydshiftMirror

// A thread's key handed across a call whose sides hold its value otherwise: the view reads the
// original's value of the thread, made the other side's, and what it stores is the original's.

private func widened(_ value: Int32) -> Int64 { Int64(value) }
private func narrowed(_ value: Int64) -> Int32 { Int32(truncatingIfNeeded: value) }

@Test(.stdLocations) func aPlacedKeyReadsTheOriginalsValueMadeOnce() throws {
    var made = 0
    let key = LocalKey<Int32> { () throws(Panic) -> Int32 in
        made += 1
        return 7
    }
    let view = key.placed(widened, narrowed)
    #expect(try view.with { (value: Int64) throws(Panic) -> Int64 in value } == 7)
    #expect(try key.with { (value: Int32) throws(Panic) -> Int32 in value } == 7)
    #expect(made == 1)
}

@Test(.stdLocations) func aPlacedKeysCellWritesTheOriginalsValue() throws {
    let key = LocalKey<Cell<Int32>> { () throws(Panic) -> Cell<Int32> in Cell(1) }
    let view = key.placed(
        { (cell: Cell<Int32>) in cell.crossed(widened, narrowed) },
        { (cell: Cell<Int64>) in cell.crossed(narrowed, widened) })
    try view.set(Int64(5))
    #expect(try key.get() == 5)
    #expect(try view.get() == 5)
}
