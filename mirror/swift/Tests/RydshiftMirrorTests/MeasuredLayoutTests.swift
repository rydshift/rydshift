// The measure of a value of an unsized type generic code is handed, `Layout::from_size_align` and
// its error, `IntErrorKind`'s hash and the standard streams' `Debug`. Each layout is one rustc
// gives with `size_of_val` and `align_of_val`, on a 64-bit target.

import Testing

@testable import RydshiftMirror

private struct Wrap<Tail> {
    let turns: UInt8
    let value: Tail
}

private struct Object: DynamicLayout {
    let layout: RustLayout
    func rustLayout() -> RustLayout { layout }
}

private func laid(_ size: Swift.Int, _ align: Swift.Int) -> RustLayout {
    RustLayout(size: size, align: align)
}

@Test func anObjectIsLaidAfterTheFieldsBeforeIt() {
    // `Wrap { turns: u8, value: dyn Debug }` made of a `u64`.
    let wrapped = Wrap(turns: 1, value: Object(layout: laid(8, 8)))
    #expect(RustLayout.measuring(wrapped, [.field("value")], [(1, 1, 0)], .object) == laid(16, 8))
}

@Test func aSliceIsCountedHoweverItIsHeld() {
    // `Wrap { turns: u8, value: [u32] }` of three, and of two through a mutable slice.
    let element = laid(4, 4)
    let three = Wrap(turns: 1, value: ArraySlice<UInt32>([1, 2, 3]))
    #expect(RustLayout.measuring(three, [.field("value")], [(1, 1, 0)], .slice(element)) == laid(16, 4))
    let two = Wrap(turns: 1, value: MutSlice(vector: Vec<UInt32>(elements: [1, 2])))
    #expect(RustLayout.measuring(two, [.field("value")], [(1, 1, 0)], .slice(element)) == laid(12, 4))
}

@Test func textBytesTuplesAndHoldersAreReached() {
    #expect(RustLayout.measuring(Str("héllo"), [], [], .text) == laid(6, 1))
    #expect(RustLayout.measuring(Vec<UInt8>(elements: [104, 105]), [], [], .bytes) == laid(2, 1))
    // `(u16, Mutex<Wrap<str>>)`: its tail through the lock, which only an accessor reads.
    let nested: (UInt16, Mutex<Wrap<Str>>) = (7, Mutex(Wrap(turns: 1, value: Str("abc"))))
    let steps: [MeasureStep] = [.field(".1"), .held, .field("value")]
    #expect(RustLayout.measuring(nested, steps, [(8, 8, 0), (1, 1, 0)], .text) == laid(16, 8))
    let cell = Cell(Wrap(turns: 2, value: Object(layout: laid(2, 2))))
    #expect(RustLayout.measuring(cell, [.held, .field("value")], [(1, 1, 0)], .object) == laid(4, 2))
}

private enum MeasuredWrap: TypeLayoutKind {
    static var rust: RustLayout { laid(0, 1) }
    static var layout: SortLayout { SortLayout(size: 0, copy: false, freeze: true) }
    static var dropFree: Swift.Bool { true }
    static var discriminant: DiscriminantLayout { DiscriminantLayout.zero }
    static func name() -> Str { Str("Wrap<dyn Debug>") }
    static func id() -> TypeId { TypeId(low: 1, high: 0) }
    static func measured(_ value: Any) -> RustLayout? {
        RustLayout.measuring(value, [.field("value")], [(1, 1, 0)], .object)
    }
}

@Test func genericCodeMeasuresByTheKindItIsHanded() {
    let wrapped = Wrap(turns: 1, value: Object(layout: laid(4, 4)))
    #expect(RustLayout.ofValue(wrapped, MeasuredWrap.self) == laid(8, 4))
}

@Test func aFutureObjectKeepsTheLayoutItWasMadeOf() {
    let future = Future<Swift.Int>()
    #expect(future.madeLayout == nil)
    // A sized future generic code is handed the layout of answers its own.
    #expect(RustLayout.ofValue(future, laid(0, 1)) == laid(0, 1))
    let object = future.laid(laid(24, 8))
    #expect(object.rustLayout() == laid(24, 8))
    #expect(RustLayout.ofValue(object, laid(0, 1)) == laid(24, 8))
}

/// What `from_size_align` gives: the layout, or `nil` for its error.
private func made(_ size: Swift.UInt, _ align: Swift.UInt) -> RustLayout? {
    switch RustLayout.fromSizeAlign(size, align) {
    case .ok(let layout): layout
    case .err: nil
    }
}

@Test func fromSizeAlignRefusesWhatRustRefuses() {
    #expect(made(8, 0) == nil)
    #expect(made(8, 3) == nil)
    #expect(made(9_223_372_036_854_775_807, 1) == laid(9_223_372_036_854_775_807, 1))
    #expect(made(9_223_372_036_854_775_800, 8) == laid(9_223_372_036_854_775_800, 8))
    #expect(made(9_223_372_036_854_775_801, 8) == nil)
    #expect(made(18_446_744_073_709_551_615, 1) == nil)
}

@Test func aLayoutErrorIsWrittenAsRustWritesIt() throws {
    #expect(try debugged((), LayoutError.Debug.self) == "LayoutError")
    let displayed = try formatted { formatter in try LayoutError.Display.fmt((), formatter) }
    #expect(displayed == "invalid parameters to Layout::from_size_align")
    #expect(try LayoutError.PartialEq.eq((), (), at: Location(file: "", line: 0, column: 0)))
}

@Test func anIntErrorKindHashesAsItsDiscriminant() throws {
    var hashed = DefaultHasher()
    try NamedVariant.IntErrorKindHash.hash(
        "NegOverflow", MutRef(get: { hashed }, set: { value in hashed = value }), DefaultHasher.Hasher.self)
    var expected = DefaultHasher()
    try DefaultHasher.Hasher.writeIsize(MutRef(get: { expected }, set: { value in expected = value }), 3)
    #expect(try DefaultHasher.Hasher.finish(hashed) == DefaultHasher.Hasher.finish(expected))
    #expect(ParseIntError.kindOf(ParseIntError(.zero)) == "Zero")
}

@Test func theStandardStreamsAreWrittenAsStructsOfNoFieldsShown() throws {
    #expect(try debugged(Stdout(), Stdout.Debug.self) == "Stdout { .. }")
    #expect(try debugged(Stderr(), Stderr.Debug.self) == "Stderr { .. }")
}
