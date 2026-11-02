import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func anRcMadeMutableLeavesItsWeakReferencesBehind() throws {
    let first = Rc(Int32(5))
    let weak = Rc.downgrade(first)
    try Rc.makeMut(first, Integer<Int32>.Clone.self).value += 1
    #expect(first.value == 6)
    #expect(Weak.upgrade(weak) == nil)
    #expect(Rc.strongCount(first) == 1)
    #expect(Rc.weakCount(first) == 0)
    let shared = Rc(Int32(1))
    let other = try Rc<Int32>.Clone.clone(shared, at: testPanicLocation)
    #expect(Rc.intoInner(other) == nil)
    #expect(Rc.strongCount(shared) == 1)
}

@Test(.stdLocations) func aRefCellCountsItsBorrows() throws {
    let cell = RefCell(Int32(1))
    let guarded = try cell.borrowMut(at: testPanicLocation)
    let debugged = Argument { formatter throws(Panic) in try RefCell<Int32>.Debug<Integer<Int32>.Debug>.fmt(cell, formatter) }
    #expect(try text(Arguments([placeholder(0)], [debugged])) == "RefCell { value: <borrowed> }")
    #expect(panicMessage { () throws(Panic) in _ = try cell.borrow(at: testPanicLocation) } == "RefCell already mutably borrowed")
    guarded.place.value = 7
    guarded.drop()
    #expect(try text(Arguments([placeholder(0)], [debugged])) == "RefCell { value: 7 }")
    let reading = try cell.borrow(at: testPanicLocation)
    #expect(panicMessage { () throws(Panic) in _ = try cell.borrowMut(at: testPanicLocation) } == "RefCell already borrowed")
    reading.drop()
    #expect(try cell.replace(9, at: testPanicLocation) == 7)
}
