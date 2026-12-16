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
    let sliced = cell.viewed { (place: MutRef<[Int32]>) in
        MutRef(get: { place.value[...] }, set: { (written: ArraySlice<Int32>) in place.value = Array(written) })
    }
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
    let sliced = cell.viewed { (place: MutRef<[Int32]>) in
        MutRef(get: { place.value[...] }, set: { (written: ArraySlice<Int32>) in place.value = Array(written) })
    }
    sliced.value[sliced.value.startIndex + 1] = 60
    #expect(cell.get() == [5, 60])
    cell.set([7, 8])
    #expect(Array(sliced.get()) == [7, 8])
}

@Test func sharedValuesAndLocksTakeAnothersContentsInPlace() throws {
    let first = Rc(Int32(1))
    let kept = first
    let second = Rc(Int32(2))
    let old = first.replace(with: second)
    #expect(kept.value == 2)
    #expect(old.value == 1)
    #expect(Rc.strongCount(second) == 1)
    old.swap(with: first)
    #expect(old.value == 2)
    #expect(first.value == 1)
    let cell = Cell(Int32(3))
    #expect(cell.replace(with: Cell(Int32(4))).get() == 3)
    let other = Cell(Int32(5))
    cell.swap(with: other)
    #expect(cell.get() == 5)
    #expect(other.get() == 4)
    let shared = RefCell(Int32(6))
    #expect(shared.replace(with: RefCell(Int32(7))).intoInner() == 6)
    #expect(shared.intoInner() == 7)
    let lock = Mutex(Int32(8))
    let unlocked = lock.replace(with: Mutex(Int32(9)))
    #expect(unlocked.value == 8)
    #expect(lock.value == 9)
    let reading = RwLock(Int32(10))
    let written = RwLock(Int32(11))
    reading.swap(with: written)
    #expect(reading.value == 11)
    #expect(written.value == 10)
    let atomic = RustAtomic<UInt32>(12)
    #expect(try atomic.replace(with: RustAtomic(13)).load(.Relaxed) == 12)
    #expect(try atomic.load(.Relaxed) == 13)
}

@Test func aBoxedSlicesMutableSliceWritesItsElements() throws {
    let boxed = Box(ArraySlice([Int32(1), 2]))
    let window = MutSlice(boxed: boxed)
    window.update { (elements: inout [Int32]) in elements[1] = 9 }
    #expect(Array(boxed.value) == [1, 9])
    #expect(window.elements == [1, 9])
}

@Test(.stdLocations) func cellsUseTheirValuesOrdering() throws {
    let small = Cell(Int32(2))
    let large = Cell(Int32(5))
    #expect(try Cell<Int32>.PartialOrd<Integer<Int32>.PartialOrd>.lt(
        small, large, at: testPanicLocation))
    #expect(try Cell<Int32>.Ord<Integer<Int32>.Ord>.cmp(small, large) == .Less)

    let left = RefCell(Int32(8))
    let right = RefCell(Int32(3))
    #expect(try RefCell<Int32>.PartialOrd<Integer<Int32>.PartialOrd>.gt(
        left, right, at: testPanicLocation))
    #expect(try RefCell<Int32>.Ord<Integer<Int32>.Ord>.cmp(left, right) == .Greater)
}

@Test func aCellMadeFromAMutableBorrowReadsAndWritesItsPlace() {
    var held = Int32(4)
    let made = Cell.fromMut(MutRef(get: { held }, set: { (written: Int32) in held = written }))
    #expect(made.get() == 4)
    made.set(9)
    #expect(held == 9)
    held = 2
    #expect(made.get() == 2)
}
