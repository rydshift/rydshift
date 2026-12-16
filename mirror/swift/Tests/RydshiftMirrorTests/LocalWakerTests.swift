// `std::task::LocalWaker`, which is a waker's `RawWaker`, and `ContextBuilder`, of the wakers and
// the data a context is built with.

import Testing

@testable import RydshiftMirror

private var countIdentity: TypeId { TypeId(low: 32, high: 0x7533_3200) }
private var unitIdentity: TypeId { TypeId(low: 0, high: 0x2829) }

private func object(_ identity: TypeId, _ value: UInt32) -> DynAny {
    DynAny(identity, shared: value, { () throws(Panic) -> Void in }, RustLayout(size: 4, align: 4))
}

@Test func aLocalWakerIsWrittenUnderItsOwnName() throws {
    let waker = Waker.noop
    let local = try debugged(waker, Waker.LocalDebug.self)
    let shared = try debugged(waker, Waker.Debug.self)
    #expect(local.hasPrefix("LocalWaker { data: 0x0, vtable: 0x"))
    #expect(Swift.String(local.dropFirst("Local".count)) == shared)
}

@Test func aContextOfAWakerAloneHasItAsItsLocalWakerAndAUnitAsItsData() {
    let waker = Waker.noop
    let context = Context(fromWaker: waker)
    #expect(context.localWaker === waker)
    let unit = MutRef(holding: object(unitIdentity, 0))
    #expect(context.ext(unit: unit).value.holds(unitIdentity))
}

@Test func aBuilderMakesAContextOfWhatEachMethodReplaced() {
    let waker = Waker.noop
    let local = Waker({ @Sendable () -> Void in })
    let built = ContextBuilder(fromWaker: waker)
        .withLocalWaker(local)
        .withExt(MutRef(holding: object(countIdentity, 3)))
        .build()
    #expect(built.waker === waker)
    #expect(built.localWaker === local)
    #expect(
        built.ext(unit: MutRef(holding: object(unitIdentity, 0))).value
            .downcastRef(countIdentity, UInt32.self) == 3)
    let other = Waker({ @Sendable () -> Void in })
    let inner = ContextBuilder(of: built).withWaker(other).build()
    #expect(inner.waker === other)
    #expect(inner.localWaker === local)
    #expect(inner.ext(unit: MutRef(holding: object(unitIdentity, 0))).value.holds(countIdentity))
}

@Test func aBuilderIsWrittenAsRustDerivesIt() throws {
    let waker = Waker.noop
    let named = try debugged(waker, Waker.Debug.self)
    let local = try debugged(waker, Waker.LocalDebug.self)
    let markers = "_marker: PhantomData<fn(&()) -> &()>, _marker2: PhantomData<*mut ()>"
    #expect(
        try debugged(ContextBuilder(fromWaker: waker), ContextBuilder.Debug.self)
            == "ContextBuilder { waker: \(named), local_waker: \(local), ext: None(()), \(markers) }")
    let withData = ContextBuilder(fromWaker: waker).withExt(MutRef(holding: object(countIdentity, 5)))
    #expect(try debugged(withData, ContextBuilder.Debug.self).contains("ext: Some(Any { .. }),"))
}
