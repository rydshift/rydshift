import Testing

@testable import RydshiftMirror

/// Eight bytes, `Copy` and `Freeze`, as the generated code declares a layout it knows.
private enum PairLayout: TypeLayoutKind {
    static var layout: SortLayout { SortLayout(size: 8, copy: true, freeze: true) }
    static var dropFree: Swift.Bool { true }
    static var rust: RustLayout { RustLayout(size: 8, align: 4) }
    static func name() -> Str { Str("(u8, u32)") }
    static func id() -> TypeId { TypeId(low: 8, high: 4) }
}

/// `(Left, Right)`, composed of what it is handed, as the generated code composes one.
private enum Composed<Left: TypeLayoutKind, Right: TypeLayoutKind>: TypeLayoutKind {
    static var rust: RustLayout { RustLayout.univariant([Left.rust, Right.rust], .rust, maybeUnsized: true) }
    static var layout: SortLayout {
        SortLayout(size: rust.size, copy: Left.layout.copy && Right.layout.copy, freeze: Left.layout.freeze && Right.layout.freeze)
    }
    static var dropFree: Swift.Bool { Left.dropFree && Right.dropFree }
    static func name() -> Str {
        SortLayout.joinedName([Str("("), Left.name(), Str(", "), Right.name(), Str(")")])
    }
    static func id() -> TypeId { fatalError("a composed layout has no identity") }
}

private func handedLayout<Layout: TypeLayoutKind>(_ layout: Layout.Type) -> (SortLayout, Str) {
    (Layout.layout, Layout.name())
}

@Test func aLayoutComposedOfWhatItIsHandedIsRustcs() {
    let (layout, name) = handedLayout(Composed<PairLayout, PairLayout>.self)
    #expect(layout.size == 16 && layout.copy && layout.freeze)
    #expect(Composed<PairLayout, PairLayout>.dropFree)
    #expect(name == Str("((u8, u32), (u8, u32))"))
}

@Test(.stdLocations) func aLayoutHandedAsATypeGivesWhatItsSortsReadAndItsName() {
    let (layout, name) = handedLayout(PairLayout.self)
    #expect(layout.size == 8 && layout.copy && layout.freeze)
    #expect(name == Str("(u8, u32)"))
}

@Test func aTableMadeInGenericCodeGrowsByTheSizeItIsHanded() {
    #expect(TableItems.Of<PairLayout>.itemSize == 8)
    #expect(TableItems.Missing.itemSize == nil)
}

/// `(Left, Right)` of layouts that may be missing, as the generated code composes the entry of a
/// table it makes: missing where either part is.
private enum MaybeComposed<Left: TableItemsKind, Right: TableItemsKind>: TableItemsKind {
    static var rust: RustLayout? {
        if case .some(let left) = Left.rust {
            if case .some(let right) = Right.rust {
                return RustLayout.univariant([left, right], .rust, maybeUnsized: true)
            }
        }
        return nil
    }
}

@Test func anEntryComposedOfLayoutsThatMayBeMissingIsMissingWhereAPartIs() {
    #expect(MaybeComposed<TableItems.Of<PairLayout>, TableItems.Of<PairLayout>>.itemSize == 16)
    #expect(MaybeComposed<TableItems.Of<PairLayout>, TableItems.Missing>.itemSize == nil)
}

/// Panics as it drops a three, which shows it ran.
private enum RefusingThree: DropGlue {
    static func drop(_ value: Int32) throws(Panic) {
        if value == 3 { try Panics.raise("dropped a three", at: testPanicLocation) }
    }
}

private func dropBoth<Glue: DropGlue>(_ first: Glue.Value, _ second: Glue.Value, _ glue: Glue.Type) throws(Panic) {
    try Glue.drop(first)
    try Glue.drop(second)
}

@Test(.stdLocations) func aGlueHandedAsATypeDropsEachValueAndNoGlueDropsNothing() throws {
    #expect(throws: Panic.self) { try dropBoth(Int32(4), Int32(3), RefusingThree.self) }
    try dropBoth(Int32(3), Int32(3), NoGlue<Int32>.self)
}

private enum Summed: AddWitness {
    typealias Value = Int32
    typealias Rhs = Int32
    typealias Output = Int32

    static func add(_ value: Int32, _ rhs: Int32, at location: Location) throws(Panic) -> Int32 { value &+ rhs }
}

private func addAndDrop<Adding: AddWitness>(
    _ left: Adding.Value, _ right: Adding.Rhs, _ adding: Adding.Type
) throws(Panic) where Adding.Output == Int32 {
    try Adding._dropOutput(try Adding.add(left, right, at: testPanicLocation))
}

@Test(.stdLocations) func anOperatorOfNoGlueDropsWhatItGivesAsNothing() throws {
    try addAndDrop(Int32(1), Int32(2), Summed.self)
}
