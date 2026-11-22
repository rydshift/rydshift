import Testing

@testable import RydshiftMirror

@Test func aStringLentToGenericCodeTakesWhatIsWrittenInPlace() throws {
    let text = RustString(bytes: Array("ABC".utf8))
    // Generic code lends what it holds through a `MutRef` of its own copy of the reference.
    var held = text
    let place = MutRef(get: { held }, set: { (written: RustString) in held = written })
    let lent = try LentExchanged<RustString>.borrowMut(place)
    lent.value = RustString()
    #expect(text.bytes.isEmpty)
    #expect(held === text)
    let previous = lent.replace(with: RustString(bytes: Array("de".utf8)))
    #expect(previous.bytes.isEmpty)
    #expect(text.bytes == Array("de".utf8))
}

@Test func aVectorLentToGenericCodeTakesWhatIsWrittenInPlace() throws {
    let numbers = Vec(elements: [Int32(3), 4])
    let lent = try LentExchanged<Vec<Int32>>.asMut(MutRef(get: { numbers }, set: { (_: Vec<Int32>) in }))
    lent.value = Vec(elements: [Int32]())
    #expect(numbers.elements.isEmpty)
}

@Test func anIteratorLentToGenericCodeTakesWhatIsWrittenInPlace() throws {
    let items = Elements([UInt8(1), 2, 3], .sequential)
    _ = try items.next()
    var held = items
    let place = MutRef(get: { held }, set: { (written: Elements<UInt8>) in held = written })
    let lent = try LentIter<Elements<UInt8>, UInt8>.borrowMut(place)
    lent.value = Elements([UInt8](), .sequential)
    #expect(held === items)
    #expect(try items.next() == nil)
    let previous = lent.replace(with: Elements([UInt8(7)], .sequential))
    #expect(try previous.next() == nil)
    #expect(try items.next() == 7)
}

@Test func anErasedIteratorSwapsWhatItHoldsThroughALentPlace() throws {
    let items: Iter<UInt8> = Elements([UInt8(4), 5], .sequential)
    let other: Iter<UInt8> = Elements([UInt8(6)], .sequential)
    let lent = try LentIter<Iter<UInt8>, UInt8>.asMut(MutRef(get: { items }, set: { (_: Iter<UInt8>) in }))
    lent.swap(with: MutRef(get: { other }, set: { (_: Iter<UInt8>) in }))
    #expect(try items.next() == 6)
    #expect(try other.next() == 4)
}

@Test func aDequeLentToGenericCodeTakesWhatIsWrittenInPlace() throws {
    let growth = VecGrowth(size: 4, align: 4)
    let deque = VecDeque<Int32>(elements: [1, 2], head: 0, growth: growth, cap: 2)
    let lent = try LentExchanged<VecDeque<Int32>>.borrowMut(MutRef(get: { deque }, set: { (_: VecDeque<Int32>) in }))
    lent.value = VecDeque<Int32>(growth: growth)
    #expect(deque.len == 0)
}
