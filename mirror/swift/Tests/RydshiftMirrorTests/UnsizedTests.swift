import Testing

@testable import RydshiftMirror

/// A struct whose last field holds what is unsized, and one made of it.
private struct Held {
    var turns: Int32
    var value: [Int32]
}

private struct Viewed {
    var turns: Int32
    var value: ArraySlice<Int32>
}

private func viewed(_ place: MutRef<Held>) -> MutRef<Viewed> {
    MutRef(
        get: { Viewed(turns: place.value.turns, value: place.value.value[...]) },
        set: { (written: Viewed) in
            place.value.turns = written.turns
            place.value.value = Array(written.value)
        })
}

// What a cell, a guard or a lock of a struct unsized is written through is the one it was made of.
@Test(.stdLocations) func aHolderOfAStructUnsizedWritesTheStruct() throws {
    let cell = RefCell(Held(turns: 1, value: [1, 2]))
    let view = cell.viewed(viewed)
    let lent = try view.borrowMut(at: testPanicLocation)
    lent.place.value.turns = 5
    lent.place.value.value[1] = 20
    #expect(!cell.tryBorrow().isOk)
    lent.drop()
    #expect(cell.value.turns == 5)
    #expect(cell.value.value == [1, 20])
    cell.value.turns = 6
    #expect(view.value.turns == 6)

    let guarded = try cell.borrowMut(at: testPanicLocation).viewed(viewed)
    guarded.place.value.turns = 7
    guarded.drop()
    #expect(cell.value.turns == 7)
    #expect(cell.tryBorrow().isOk)

    let mutex = Mutex(Held(turns: 1, value: []))
    mutex.viewed(viewed).value.turns = 2
    #expect(mutex.value.turns == 2)
    let lock = RwLock(Held(turns: 1, value: []))
    lock.viewed(viewed).value.turns = 3
    #expect(lock.value.turns == 3)
    let plain = Cell(Held(turns: 1, value: []))
    plain.viewed(viewed).value.turns = 4
    #expect(plain.value.turns == 4)
}

// A reader and one of the object of what it reads read one buffer.
@Test(.stdLocations) func aReaderUnsizedSharesItsBuffer() throws {
    let reader = BufReader<Int32>.withCapacity(4, 1)
    reader.buf = [1, 2, 3, 4]
    reader.filled = 4
    let view = reader.around("object")
    view.consumed(1)
    #expect(Array(reader.buffer()) == [2, 3, 4])
    reader.consumed(2)
    #expect(Array(view.buffer()) == [4])
    #expect(view.getRef() == "object")
}
