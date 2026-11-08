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

// A cell of an array unsized to one of a slice shares its borrows and its elements.
@Test(.stdLocations) func aCellOfASliceSharesTheCellOfTheArray() throws {
    let cell = RefCell([Int32(1), 2])
    let sliced = cell.sliced()
    let lent = try sliced.borrowMut(at: testPanicLocation)
    lent.place.value[lent.place.value.startIndex] = 10
    #expect(!cell.tryBorrow().isOk)
    lent.release()
    #expect(cell.value == [10, 2])
    cell.value[1] = 20
    #expect(Array(sliced.value) == [10, 20])
}

// A weak reference unsized keeps the allocation's counts.
@Test(.stdLocations) func aWeakReferenceUnsizedKeepsItsCounts() throws {
    let strong = Rc([Int32(3), 4])
    let weak = Rc.downgrade(strong).unsized { (place: MutRef<[Int32]>) in place.value[...] }
    #expect(Weak.strongCount(weak) == 1)
    #expect(Weak.upgrade(weak).map { (upgraded: Rc<ArraySlice<Int32>>) in Array(upgraded.value) } == [3, 4])
    #expect(Weak.upgrade(Weak<[Int32]>().unsized { (place: MutRef<[Int32]>) in place.value[...] }) == nil)
}

// A context written through a `&mut` of it holds the other's waker.
@Test(.stdLocations) func aContextReplacedHoldsTheOthersWaker() {
    let context = Context(fromWaker: Waker.noop)
    let waker = Waker(nil)
    let previous = context.replace(with: Context(fromWaker: waker))
    #expect(context.waker === waker)
    #expect(previous.waker === Waker.noop)
}

// A plain cell of an array unsized to one of a slice shares its elements.
@Test(.stdLocations) func aPlainCellOfASliceSharesTheCellOfTheArray() {
    let cell = Cell([Int32(5), 6])
    let sliced = cell.sliced()
    sliced.value[sliced.value.startIndex + 1] = 60
    #expect(cell.get() == [5, 60])
    cell.set([7, 8])
    #expect(Array(sliced.get()) == [7, 8])
}
