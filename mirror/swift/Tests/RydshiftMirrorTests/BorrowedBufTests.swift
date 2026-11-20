import Testing

@testable import RydshiftMirror

/// A place holding `bytes`, which a buffer lends.
private func lending(_ bytes: [UInt8]) -> (MutSlice<UInt8>, () -> [UInt8]) {
    var held = bytes
    let slice = MutSlice(array: MutRef(get: { held }, set: { (written: [UInt8]) in held = written }))
    return (slice, { held })
}

@Test(.stdLocations) func aCursorFillsItsBufferFromTheStart() throws {
    let (slice, held) = lending([7, 7, 7, 7])
    let buffer = BorrowedBuf.fromInit(slice)
    let cursor = buffer.unfilled()
    #expect(cursor.capacity() == 4 && cursor.written() == 0 && cursor.isInit())
    try cursor.append([1, 2])
    #expect(Array(buffer.filledPart()) == [1, 2])
    #expect(buffer.len() == 2 && buffer.capacity() == 4)
    _ = try cursor.reborrow().advanceChecked(1)
    #expect(cursor.written() == 3 && held() == [1, 2, 7, 7])
    #expect(try debugged(buffer, BorrowedBuf<UInt8>.Debug.self) == "BorrowedBuf { init: true, filled: 3, capacity: 4 }")
    #expect(buffer.clear().len() == 0)
}

@Test(.stdLocations) func aCursorPanicsPastItsRoomAndWhatIsInitialized() {
    let (room, _) = lending([0])
    #expect(panicMessage { () throws(Panic) in
        try BorrowedBuf.fromInit(room).unfilled().append([1, 2])
    } == "assertion failed: self.capacity() >= buf.len()")
    let unknown = BorrowedBuf<UInt8>.fromUninit(MutSlice(array: MutRef(get: { [nil, nil] }, set: { _ in })))
    #expect(panicMessage { () throws(Panic) in
        _ = try unknown.unfilled().advanceChecked(1)
    } == "assertion failed: n <= init_unfilled")
}

@Test(.stdLocations) func anUnfilledBufFillsTheCursorsBuffer() throws {
    let (slice, held) = lending([0, 0, 0])
    let buffer = BorrowedBuf.fromInit(slice)
    let cursor = buffer.unfilled()
    try cursor.append([5])
    let before = try cursor.withUnfilledBuf { (inner: MutRef<BorrowedBuf<UInt8>>) throws(Panic) -> Swift.UInt in
        let room = inner.value.capacity()
        try inner.value.unfilled().append([6])
        return room
    }
    #expect(before == 2 && cursor.written() == 2 && held() == [5, 6, 0])
}

@Test(.stdLocations) func anUnfilledBufReplacedPanics() {
    let (slice, _) = lending([0, 0])
    let cursor = BorrowedBuf.fromInit(slice).unfilled()
    let (other, _) = lending([0])
    #expect(panicMessage { () throws(Panic) in
        try cursor.withUnfilledBuf { (inner: MutRef<BorrowedBuf<UInt8>>) throws(Panic) in
            inner.value = BorrowedBuf.fromInit(other)
        }
    } == "assertion failed: core::ptr::eq(prev_ptr, buf.buf)")
    #expect(cursor.written() == 0)
}

@Test(.stdLocations) func ensuringInitMakesEachUnknownElementItsDefault() throws {
    var slots: [UInt8?] = [nil, nil, nil]
    let buffer = BorrowedBuf<UInt8>.fromUninit(MutSlice(array: MutRef(
        get: { slots }, set: { (written: [UInt8?]) in slots = written })))
    let cursor = buffer.unfilled()
    #expect(!cursor.isInit())
    let made = try cursor.ensureInit(Integer<UInt8>.Default.self)
    #expect(Array(made.shared) == [0, 0, 0] && cursor.isInit() && slots == [0, 0, 0])
    #expect(try debugged(BorrowedBuf.fromCursor(cursor), BorrowedBuf<UInt8>.Debug.self)
        == "BorrowedBuf { init: true, filled: 0, capacity: 3 }")
}
