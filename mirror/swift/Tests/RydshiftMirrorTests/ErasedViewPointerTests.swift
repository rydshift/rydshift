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

@Test func aSlicePointerErasedKeepsWhereItsFirstElementLies() {
    let slice = MutSlice(vector: Vec<Int32>(elements: [1, 2, 3, 4]))
    let tail = slice.window(2..<4)
    let erased = Words.erased(tail)
    #expect(RawPointers.Erased.address(erased) == Words.address(tail))
    #expect(RawPointers.Erased.address(erased) &- RawPointers.Erased.address(Words.erased(slice)) == 8)
    #expect(Words.erased(nil) == nil)
}

@Test func aTextPointerLiesWhereItsTextDoesAndKeepsItErased() {
    let text = RawPointers.placedText(Str("text"))
    let pointer: MutRef<Str>? = text
    #expect(RawPointers.Text.address(pointer) == text.placeAddress?.address)
    #expect(RawPointers.Text.extent(pointer) == 4)
    #expect(RawPointers.Text.address(nil) == 0)
    let erased = RawPointers.Text.erased(pointer)
    #expect(RawPointers.Erased.address(erased) == RawPointers.Text.address(pointer))
    let unerased = RawPointers.Text.unerased(erased)
    #expect(RawPointers.Text.address(unerased) == RawPointers.Text.address(pointer))
    #expect(unerased?.value == text.value)
    #expect(RawPointers.Text.unerased(nil) == nil)
}

@Test func aUnitPointerIsErasedAndKeepsWhereTheUnitLies() {
    let place = RawPointers.storage(4)
    let erased = RawPointers.erasedUnit(RawPointers.fixed((), at: place))
    #expect(RawPointers.Erased.address(erased) == place.address)
    #expect(RawPointers.unitPlace(erased).placeAddress?.address == place.address)
    #expect(RawPointers.Erased.address(RawPointers.erasedUnit(RawPointers.unit())) == 1)
}
