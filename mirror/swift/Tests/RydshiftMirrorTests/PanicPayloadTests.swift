import Testing

@testable import RydshiftMirror

private var payloadTestIdentity: TypeId { TypeId(low: 0x5041_594c_4f41_4400, high: 0x4e4f_4953_5900) }

/// A `DynAny` that owns `value`, as a `Box<dyn Any>` made of a box of it does, whose glue records
/// the value in `dropped`.
private func payloadTestObject(_ value: UInt32, _ dropped: Box<[UInt32]>) -> DynAny {
    let held = Box(value)
    return DynAny(
        payloadTestIdentity,
        place: MutRef(get: { held.value }, set: { (written: UInt32) in held.value = written }),
        { () throws(Panic) -> Void in dropped.value.append(held.value) }, RustLayout(size: 4, align: 4))
}

@Test(.stdLocations) func aCaughtPayloadDropsItsValueOnlyWhereTheProgramDropsIt() throws {
    let dropped = Box<[UInt32]>([])
    let payload = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(1, dropped), at: testPanicLocation)
    }.errValue
    #expect(dropped.value.isEmpty)
    #expect(payload.value.downcastRef(payloadTestIdentity, UInt32.self) == 1)
    try payload.value.drop()
    #expect(dropped.value == [1])
}

@Test(.stdLocations) func aPayloadDowncastToItsTypeNoLongerDropsTheValue() {
    let dropped = Box<[UInt32]>([])
    let payload = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(2, dropped), at: testPanicLocation)
    }.errValue
    let refused = payload.downcast(TypeId.string, RustString.self)
    #expect(refused.errValue === payload)
    let taken = payload.downcast(payloadTestIdentity, UInt32.self)
    #expect(taken.okValue.value == 2)
    #expect(dropped.value.isEmpty)
}

@Test(.stdLocations) func aResumedPayloadIsTheSameValueCaughtAgain() throws {
    let dropped = Box<[UInt32]>([])
    let first = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.panicAny(payloadTestObject(3, dropped), at: testPanicLocation)
    }.errValue
    let second = Panics.catchUnwind { () throws(Panic) -> Int32 in
        try Panics.resumeUnwind(first)
    }.errValue
    #expect(second.value.downcastRef(payloadTestIdentity, UInt32.self) == 3)
    #expect(dropped.value.isEmpty)
    try second.value.drop()
    #expect(dropped.value == [3])
}

@Test(.stdLocations) func aPanicDropsTheValueItCarriesAndNothingOfItsText() throws {
    let dropped = Box<[UInt32]>([])
    try Panic("text", at: testPanicLocation).dropPayload()
    try Panics.carrying(payloadTestObject(4, dropped), at: testPanicLocation).dropPayload()
    #expect(dropped.value == [4])
}

@Test(.stdLocations) func aJoinGivesThePayloadOfTheThreadsPanic() throws {
    let dropped = Box<[UInt32]>([])
    let handle = try Threads.spawn(
        { () throws(Panic) -> Int32 in
            try Panics.panicAny(payloadTestObject(5, dropped), at: testPanicLocation)
        }, drop: nil)
    let payload = handle.join().errValue
    #expect(dropped.value.isEmpty)
    try payload.value.drop()
    #expect(dropped.value == [5])
}

@Test(.stdLocations) func aThreadNothingJoinsDropsItsPayloadWithItsPacket() throws {
    let dropped = Box<[UInt32]>([])
    let handle = try Threads.spawn(
        { () throws(Panic) -> Int32 in
            try Panics.panicAny(payloadTestObject(6, dropped), at: testPanicLocation)
        }, drop: nil)
    while !handle.isFinished() {
        Threads.sleep(RustDuration.fromMillis(1))
    }
    handle.drop()
    #expect(dropped.value == [6])
}
