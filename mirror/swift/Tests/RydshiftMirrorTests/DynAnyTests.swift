import Testing

@testable import RydshiftMirror

private var unsignedIdentity: TypeId { TypeId(low: 32, high: 0x7533_3200) }
private var textIdentity: TypeId { TypeId(low: 0x5374_7269_6e67, high: 0x7374_6400) }

@Test(.stdLocations) func aDynAnyIsToldApartByTheIdentityOfItsType() {
    let object = DynAny(unsignedIdentity, shared: UInt32(7), { () throws(Panic) -> Void in }, RustLayout(size: 4, align: 4))
    #expect(object.typeId() == unsignedIdentity)
    #expect(object.holds(unsignedIdentity))
    #expect(!object.holds(textIdentity))
    #expect(object.downcastRef(unsignedIdentity, UInt32.self) == 7)
    #expect(object.downcastRef(textIdentity, RustString.self) == nil)
}

@Test(.stdLocations) func aDynAnyOfAPlaceLendsItMutably() throws {
    let boxed = Box(UInt32(41))
    let object = DynAny(
        unsignedIdentity, place: MutRef(get: { boxed.value }, set: { (written: UInt32) in boxed.value = written }),
        { () throws(Panic) -> Void in }, RustLayout(size: 4, align: 4))
    #expect(object.downcastMut(textIdentity, RustString.self) == nil)
    let lent = try #require(object.downcastMut(unsignedIdentity, UInt32.self))
    lent.value += 1
    #expect(boxed.value == 42)
    #expect(object.downcastRef(unsignedIdentity, UInt32.self) == 42)
}

@Test(.stdLocations) func aBoxedDynAnyGivesUpItsValueOnlyAsItsOwnType() throws {
    let dropped = Box<[Swift.String]>([])
    let held = Box(UInt32(5))
    let object = DynAny(
        unsignedIdentity, place: MutRef(get: { held.value }, set: { (written: UInt32) in held.value = written }),
        { () throws(Panic) -> Void in dropped.value.append("five") }, RustLayout(size: 4, align: 4))
    let boxed = Box(object)
    let refused = boxed.downcast(textIdentity, RustString.self)
    #expect(!refused.isOk)
    #expect(refused.errValue === boxed)
    let taken = boxed.downcast(unsignedIdentity, UInt32.self)
    #expect(taken.okValue.value == 5)
    #expect(dropped.value.isEmpty)
    try boxed.value.drop()
    #expect(dropped.value == ["five"])
}
