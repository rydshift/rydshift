import Testing

@testable import RydshiftMirror

private enum PairName: TypeName {
    static func name() -> Str { Str("(u8, u32)") }
}

/// Eight bytes, `Copy` and `Freeze`: a size of 0b1000.
private typealias PairLayout = SortLayout.Named<
    SortLayout.Of<
        SortLayout.Twice<SortLayout.Twice<SortLayout.Twice<SortLayout.TwicePlusOne<SortLayout.Zero>>>>,
        SortLayout.Yes, SortLayout.Yes
    >,
    PairName
>

private func handedLayout<Layout: TypeLayoutKind>(_ layout: Layout.Type) -> (SortLayout, Str) {
    (Layout.layout, Layout.name())
}

@Test(.stdLocations) func aLayoutHandedAsATypeGivesWhatItsSortsReadAndItsName() {
    let (layout, name) = handedLayout(PairLayout.self)
    #expect(layout.size == 8 && layout.copy && layout.freeze)
    #expect(name == Str("(u8, u32)"))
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
