import Testing

@testable import RydshiftMirror

/// The entries of an island that is never reached: a value that moves asks it nothing.
private var unreached: IslandEntries {
    IslandEntries(
        key: "unreached",
        outcome: { 0 }, message: { nil }, messageLength: { 0 }, locationFile: { nil },
        locationFileLength: { 0 }, locationLine: { 0 }, locationColumn: { 0 }, programPanic: { 0 },
        input: { _ in nil }, output: { nil }, outputLength: { 0 }, writeOut: {}, flushOut: {},
        nameThread: {}, callerSite: { _, _ in }, errorFormat: {}, errorSource: {},
        errorDescription: {}, errorCause: {}, errorRelease: { _ in }, cellAct: {}, cellNews: {},
        sharedHold: {}, sharedCounts: {}, sharedUpgrade: {})
}

private let number: [UInt8] = [0, 0, 0, 0, 0, 0, 0, 0]

/// The bytes `value` moves as, and what is read of them.
private func moved<Value>(_ codec: IslandCodec<Value>, _ value: Value) throws -> ([UInt8], Value) {
    var writer = IslandWriter()
    try codec.encode(value, &writer)
    var reader = IslandReader(bytes: writer.bytes)
    let read = try codec.decode(&reader)
    try reader.finish()
    return (writer.bytes, read)
}

@Test(.stdLocations) func anAtomicMovesAsItsValue() throws {
    let (bytes, read) = try moved(IslandCodecs.atomic(unreached, IslandCodecs.i64), RustAtomic<Int64>(-2))
    #expect(bytes == number + [254, 255, 255, 255, 255, 255, 255, 255])
    #expect(read.intoInner() == -2)
}

@Test(.stdLocations) func aOnceCellMovesAsWhetherItHoldsAValueThenTheValue() throws {
    let codec = IslandCodecs.once(unreached, IslandCodecs.u8, kind: .lock)
    let full = OnceCell<UInt8>(kind: .lock)
    full.slot = 6
    let (fullBytes, fullRead) = try moved(codec, full)
    #expect(fullBytes == number + [1, 6])
    #expect(fullRead.slot == 6)
    #expect(fullRead.kind == .lock)
    let (emptyBytes, emptyRead) = try moved(codec, OnceCell<UInt8>(kind: .lock))
    #expect(emptyBytes == number + [0])
    #expect(emptyRead.slot == nil)
}

@Test(.stdLocations) func aMutexMovesAsWhetherALeakedGuardHoldsItWhetherItIsPoisonedThenItsValue() throws {
    let codec = IslandCodecs.mutex(unreached, IslandCodecs.u32)
    let poisoned = Mutex<UInt32>(unread: 9)
    poisoned.holdAsLeft(0, poisoned: true)
    let (poisonedBytes, poisonedRead) = try moved(codec, poisoned)
    #expect(poisonedBytes == number + [0, 1, 9, 0, 0, 0])
    #expect(poisonedRead.isPoisoned)
    #expect(poisonedRead.heldState == 0)
    let locked = Mutex<UInt32>(unread: 9)
    locked.holdAsLeft(-1, poisoned: false)
    let (lockedBytes, lockedRead) = try moved(codec, locked)
    #expect(lockedBytes == number + [1, 0, 9, 0, 0, 0])
    #expect(lockedRead.heldState == -1)
    #expect(lockedRead.value == 9)
}

@Test(.stdLocations) func aRwLockMovesAsLeakedGuardsHoldIt() throws {
    let codec = IslandCodecs.rwLock(unreached, IslandCodecs.u8)
    let read = RwLock<UInt8>(unread: 5)
    read.holdAsLeft(1, poisoned: false)
    let (readBytes, readRead) = try moved(codec, read)
    #expect(readBytes == number + [1, 0, 5])
    #expect(readRead.heldState == 1)
    let written = RwLock<UInt8>(unread: 5)
    written.holdAsLeft(-1, poisoned: false)
    let (writtenBytes, writtenRead) = try moved(codec, written)
    #expect(writtenBytes == number + [255, 0, 5])
    #expect(writtenRead.heldState == -1)
}
