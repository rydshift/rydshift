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
