import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func anRcOfATraitObjectSharesItsAllocationsCounts() throws {
    let concrete = Rc(Int32(4))
    let object = try Rc<Int32>.Clone.clone(concrete, at: testPanicLocation).unsized { (place: MutRef<Int32>) -> () -> Int32 in
        { place.value * 2 }
    }
    #expect(object.value() == 8)
    #expect(Rc.strongCount(concrete) == 2)
    let again = try Rc<() -> Int32>.Clone.clone(object, at: testPanicLocation)
    #expect(Rc.strongCount(concrete) == 3)
    let other = try Rc<Int32>.Clone.clone(concrete, at: testPanicLocation).unsized { (place: MutRef<Int32>) -> () -> Int32 in
        { place.value }
    }
    #expect(Rc.ptrEq(object, other))
    var dropped: [Int32] = []
    try concrete.release { (value: Int32) throws(Panic) in dropped.append(value) }
    try other.release { (read: () -> Int32) throws(Panic) in dropped.append(read()) }
    try again.release { (read: () -> Int32) throws(Panic) in dropped.append(read()) }
    #expect(dropped.isEmpty)
    #expect(Rc.strongCount(object) == 1)
    try object.release { (read: () -> Int32) throws(Panic) in dropped.append(read()) }
    #expect(dropped == [8])
}

@Test(.stdLocations) func aCellOfATraitObjectSharesItsCellsBorrows() throws {
    let cell = RefCell(Int32(1))
    let object = cell.unsized { (place: MutRef<Int32>) -> () -> Void in
        { place.value += 1 }
    }
    let guarded = try object.borrowMut(at: testPanicLocation)
    #expect(panicMessage { () throws(Panic) in _ = try cell.borrow(at: testPanicLocation) } == "RefCell already mutably borrowed")
    guarded.value()
    guarded.drop()
    let reading = try cell.borrow(at: testPanicLocation)
    #expect(panicMessage { () throws(Panic) in _ = try object.borrowMut(at: testPanicLocation) } == "RefCell already borrowed")
    reading.drop()
    #expect(cell.value == 2)
}

@Test(.stdLocations) func anRcOfACellOfATraitObjectWritesTheSourceCell() throws {
    let concrete = Rc(RefCell(Int32(3)))
    let object = try Rc<RefCell<Int32>>.Clone.clone(concrete, at: testPanicLocation).unsized {
        (cell: MutRef<RefCell<Int32>>) -> RefCell<() -> Void> in
        cell.value.unsized { (place: MutRef<Int32>) -> () -> Void in { place.value *= 2 } }
    }
    let guarded = try object.value.borrowMut(at: testPanicLocation)
    guarded.value()
    guarded.drop()
    #expect(concrete.value.value == 6)
    #expect(Rc.strongCount(object) == 2)
}
