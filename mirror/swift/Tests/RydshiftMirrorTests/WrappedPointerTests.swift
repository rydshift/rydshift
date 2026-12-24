import Testing

@testable import RydshiftMirror

/// The layout of an element of four bytes.
private enum Word: TypeLayoutKind {
    static var rust: RustLayout { RustLayout(size: 4, align: 4) }
    static var layout: SortLayout { SortLayout(size: 4, copy: true, freeze: true) }
    static var dropFree: Swift.Bool { true }
    static func name() -> Str { Str("u32") }
    static func id() -> TypeId { TypeId(low: 4, high: 0) }
    static func measured(_ value: Any) -> RustLayout? { nil }
}

private typealias Words = RawPointers.Elements<Int32, Word>

/// A struct that ends in a slice of words, beside a field that takes no bytes.
private struct CountedWords {
    var marker: ()
    var words: ArraySlice<Int32>
}

/// A struct that ends in text.
private struct Named {
    var name: Str
}

@Test func aSlicePointerWrappedReadsAndWritesTheElementsWhereTheyLie() throws {
    let slice = MutSlice(vector: Vec<Int32>(elements: [1, 2, 3, 4]))
    let tail = slice.window(1..<4)
    let wrapped = try #require(
        Words.wrapped(tail, in: { CountedWords(marker: (), words: $0) }, field: { $0.words }))
    #expect(Array(wrapped.value.words) == [2, 3, 4])
    wrapped.value.words[wrapped.value.words.startIndex] = 20
    #expect(slice[1] == 20)
    #expect(slice[0] == 1)
    #expect(wrapped.placeAddress?.address == Words.address(tail))
    #expect(Words.wrapped(nil, in: { CountedWords(marker: (), words: $0) }, field: { $0.words }) == nil)
}

@Test func aTextPointerWrappedReadsAndWritesTheTextWhereItLies() throws {
    let string = RustString(Str("name"))
    let text = string.lentStr()
    let wrapped = try #require(
        RawPointers.Text.wrapped(text, in: { Named(name: $0) }, field: { $0.name }))
    #expect(wrapped.value.name == Str("name"))
    #expect(wrapped.placeAddress?.address == RawPointers.Text.address(text))
    wrapped.value = Named(name: Str("NAME"))
    #expect(string.str == Str("NAME"))
    #expect(RawPointers.Text.wrapped(nil, in: { Named(name: $0) }, field: { $0.name }) == nil)
}

@Test func aTextPointerGivesItsFirstByteWhereTheTextLies() throws {
    let string = RustString(Str("éa"))
    let text = string.lentStr()
    let first = try #require(RawPointers.textFirstByte(text))
    #expect(first.value == 0xC3)
    #expect(first.placeAddress?.address == RawPointers.Text.address(text))
    let ascii = RustString(Str("abc"))
    let byte = try #require(RawPointers.textFirstByte(ascii.lentStr()))
    byte.value = 0x41
    #expect(ascii.str == Str("Abc"))
    #expect(RawPointers.textFirstByte(nil) == nil)
}
