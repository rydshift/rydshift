import Testing

@testable import RydshiftMirror

private var payloadTestIdentity: TypeId { TypeId(Str("Adt(PayloadTestNoisy)")) }

/// A `DynAny` that owns `value`, as a `Box<dyn Any>` made of a box of it does, whose glue records
/// the value in `dropped`.
private func payloadTestObject(_ value: UInt32, _ dropped: Box<[UInt32]>) -> DynAny {
    let held = Box(value)
    return DynAny(
        payloadTestIdentity,
        place: MutRef(get: { held.value }, set: { (written: UInt32) in held.value = written }),
        { () throws(Panic) -> Void in dropped.value.append(held.value) })
}

@Test func aCaughtPayloadDropsItsValueOnlyWhereTheProgramDropsIt() throws {
    let dropped = Box<[UInt32]>([])
    let payload = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(1, dropped))
    }.errValue
    #expect(dropped.value.isEmpty)
    #expect(payload.value.downcastRef(payloadTestIdentity, UInt32.self) == 1)
    try payload.value.drop()
    #expect(dropped.value == [1])
}

@Test func aPayloadDowncastToItsTypeNoLongerDropsTheValue() {
    let dropped = Box<[UInt32]>([])
    let payload = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(2, dropped))
    }.errValue
    let refused = payload.downcast(TypeId.string, RustString.self)
    #expect(refused.errValue === payload)
    let taken = payload.downcast(payloadTestIdentity, UInt32.self)
    #expect(taken.okValue.value == 2)
    #expect(dropped.value.isEmpty)
}

@Test func aResumedPayloadIsTheSameValueCaughtAgain() throws {
    let dropped = Box<[UInt32]>([])
    let first = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(3, dropped))
    }.errValue
    let second = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.resumeUnwind(first)
    }.errValue
    #expect(second.value.downcastRef(payloadTestIdentity, UInt32.self) == 3)
    #expect(dropped.value.isEmpty)
    try second.value.drop()
    #expect(dropped.value == [3])
}

@Test func aPanicDropsTheValueItCarriesAndNothingOfItsText() throws {
    let dropped = Box<[UInt32]>([])
    try Panic("text").dropPayload()
    try Panics.carrying(payloadTestObject(4, dropped)).dropPayload()
    #expect(dropped.value == [4])
}

@Test func aJoinGivesThePayloadOfTheThreadsPanic() throws {
    let dropped = Box<[UInt32]>([])
    let handle = try Threads.spawn(
        { () throws(Panic) -> Int32 in try Panics.panicAny(payloadTestObject(5, dropped)) }, drop: nil)
    let payload = handle.join().errValue
    #expect(dropped.value.isEmpty)
    try payload.value.drop()
    #expect(dropped.value == [5])
}

@Test func aThreadNothingJoinsDropsItsPayloadWithItsPacket() throws {
    let dropped = Box<[UInt32]>([])
    let handle = try Threads.spawn(
        { () throws(Panic) -> Int32 in try Panics.panicAny(payloadTestObject(6, dropped)) }, drop: nil)
    while !handle.isFinished() {
        Threads.sleep(RustDuration.fromMillis(1))
    }
    handle.drop()
    #expect(dropped.value == [6])
}
