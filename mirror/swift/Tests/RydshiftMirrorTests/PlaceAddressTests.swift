import Testing

@testable import RydshiftMirror

// A pointer to a value Swift holds by value keeps where the place it was made of lies: in storage
// the runtime reserves for the variable, at the offset rustc lays the place out at.

private struct Pair {
    var first: Int32
    var second: Int32
}

private typealias Valued = RawPointers.Valued<Pair>
private let here = Location(file: "src/lib.rs", line: 1, column: 1)

/// The `MutRef` of `held`, at `address`.
private func pointer(_ held: Place<Pair>, at address: PlaceAddress?) -> MutRef<Pair> {
    MutRef(get: { held.value }, set: { held.value = $0 }).placed(at: address)
}

@Test(.stdLocations) func pointersToOneVariableAreTheSameAndToTwoAreNot() throws {
    let first = Place(Pair(first: 1, second: 2))
    let second = Place(Pair(first: 1, second: 2))
    let firstStorage = RawPointers.storage(8)
    let secondStorage = RawPointers.storage(8)
    let at: MutRef<Pair>? = pointer(first, at: firstStorage)
    let again: MutRef<Pair>? = pointer(first, at: firstStorage)
    let other: MutRef<Pair>? = pointer(second, at: secondStorage)
    #expect(try RawPointers.Thin<Valued>.eq(at, again, at: here))
    #expect(!(try RawPointers.Thin<Valued>.eq(at, other, at: here)))
    #expect(try RawPointers.Thin<Valued>.cmp(at, again) == .Equal)
    #expect(Valued.address(at) == Valued.address(again))
    #expect(Valued.address(nil) == 0)
    #expect(try RawPointers.Thin<Valued>.cmp(nil, at) == .Less)
}

@Test(.stdLocations) func aPartLiesAtItsOffsetWithinTheVariable() {
    let storage = RawPointers.storage(8)
    let whole = storage.address
    #expect(RawPointers.at(storage, 4)?.address == whole + 4)
    #expect(RawPointers.at(storage, 0)?.address == whole)
    #expect(RawPointers.at(nil, 4) == nil)
    // No other variable's storage holds an address within this one's.
    let next = RawPointers.storage(8).address
    #expect(next < whole || next >= whole + 8)
}

@Test(.stdLocations) func aPointerErasedAndCastBackKeepsItsAddress() throws {
    let held = Place(Pair(first: 3, second: 4))
    let storage = RawPointers.storage(8)
    let at: MutRef<Pair>? = pointer(held, at: storage)
    let erased = Valued.erased(at)
    #expect(RawPointers.Erased.address(erased) == storage.address)
    let back = Valued.unerased(erased)
    #expect(Valued.address(back) == storage.address)
    back?.value.first = 9
    #expect(held.value.first == 9)
    #expect(Valued.erased(nil) == nil)
}

@Test(.stdLocations) func aPointerMadeOfASharedReferenceKeepsItsAddress() {
    let storage = RawPointers.storage(4)
    let fixed: MutRef<Int32>? = RawPointers.fixed(5, at: storage)
    #expect(RawPointers.Valued<Int32>.address(fixed) == storage.address)
    #expect(RawPointers.placeAddress(fixed)?.address == storage.address)
    #expect(fixed?.value == 5)
}

/// A trait object made of a place, as a conformer of the crate's is.
private struct Lent: DynamicLayout {
    var placeAddress: PlaceAddress?
    func rustLayout() -> RustLayout { RustLayout(size: 8, align: 4) }
}

/// One of another impl.
private struct OtherLent: DynamicLayout {
    var placeAddress: PlaceAddress?
    func rustLayout() -> RustLayout { RustLayout(size: 8, align: 4) }
}

@Test(.stdLocations) func aTraitObjectPointerHasTheAddressOfItsValueAndComparesByItsVtable() throws {
    typealias Dynamic = RawPointers.Dynamic<any DynamicLayout>
    let storage = RawPointers.storage(8)
    let object: MutRef<any DynamicLayout>? = RawPointers.fixed(Lent(placeAddress: storage))
    let other: MutRef<any DynamicLayout>? = RawPointers.fixed(OtherLent(placeAddress: storage))
    #expect(Dynamic.address(object) == storage.address)
    #expect(Dynamic.address(other) == storage.address)
    #expect(Dynamic.extent(object) != Dynamic.extent(other))
    #expect(!(try RawPointers.Thin<Dynamic>.eq(object, other, at: here)))
    #expect(try RawPointers.Thin<Dynamic>.eq(object, RawPointers.fixed(Lent(placeAddress: storage)), at: here))
    #expect(RawPointers.Erased.address(Dynamic.erased(object)) == storage.address)
}

@Test(.stdLocations) func aCountedValueLiesInItsAllocation() {
    let held = Place(Pair(first: 1, second: 1))
    let at = RawPointers.fixed(held.value, at: PlaceAddress(held))
    #expect(RawPointers.Valued<Pair>.address(at) == RawPointers.objectAddress(held))
}

@Test(.stdLocations) func aPlaceInABoxLiesWhereTheBoxKeepsItAndAnotherBoxsDoesNot() {
    let boxed = Box(Pair(first: 1, second: 2))
    let other = Box(Pair(first: 1, second: 2))
    let lying = RawPointers.placeAddress(ofBox: boxed)
    #expect(lying?.address == boxed.lying.address)
    #expect(lying?.address == RawPointers.placeAddress(ofBox: boxed)?.address)
    #expect(lying?.address != RawPointers.placeAddress(ofBox: other)?.address)
    #expect(RawPointers.at(lying, 4)?.address == boxed.lying.address + 4)
}

@Test(.stdLocations) func aBoxOfAFunctionGenericCodeMadeLiesAtItsAlignmentWhereItIsZeroSized() {
    let held = RydshiftMirror.Owning<Int32>({ () throws(Panic) -> Int32 in 1 }, drop: nil)
    #expect(RawPointers.dangling(held, layout: RustLayout(size: 8, align: 8)).dangling == nil)
    #expect(RawPointers.dangling(held, layout: RustLayout(size: 0, align: 4)).dangling == 4)
}
