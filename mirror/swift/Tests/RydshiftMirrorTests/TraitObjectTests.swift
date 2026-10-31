import Testing

@testable import RydshiftMirror

@Test func anRcOfATraitObjectSharesItsAllocationsCounts() throws {
    let concrete = Rc(Int32(4))
    let object = try Rc<Int32>.Clone.clone(concrete).unsized { (place: MutRef<Int32>) -> () -> Int32 in
        { place.value * 2 }
    }
    #expect(object.value() == 8)
    #expect(Rc.strongCount(concrete) == 2)
    let again = try Rc<() -> Int32>.Clone.clone(object)
    #expect(Rc.strongCount(concrete) == 3)
    let other = try Rc<Int32>.Clone.clone(concrete).unsized { (place: MutRef<Int32>) -> () -> Int32 in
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

@Test func aCellOfATraitObjectSharesItsCellsBorrows() throws {
    let cell = RefCell(Int32(1))
    let object = cell.unsized { (place: MutRef<Int32>) -> () -> Void in
        { place.value += 1 }
    }
    let guarded = try object.borrowMut()
    #expect(panicMessage { () throws(Panic) in _ = try cell.borrow() } == "RefCell already mutably borrowed")
    guarded.value()
    guarded.drop()
    let reading = try cell.borrow()
    #expect(panicMessage { () throws(Panic) in _ = try object.borrowMut() } == "RefCell already borrowed")
    reading.drop()
    #expect(cell.value == 2)
}

@Test func anRcOfACellOfATraitObjectWritesTheSourceCell() throws {
    let concrete = Rc(RefCell(Int32(3)))
    let object = try Rc<RefCell<Int32>>.Clone.clone(concrete).unsized {
        (cell: MutRef<RefCell<Int32>>) -> RefCell<() -> Void> in
        cell.value.unsized { (place: MutRef<Int32>) -> () -> Void in { place.value *= 2 } }
    }
    let guarded = try object.value.borrowMut()
    guarded.value()
    guarded.drop()
    #expect(concrete.value.value == 6)
    #expect(Rc.strongCount(object) == 2)
}
