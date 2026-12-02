import Testing

@testable import RydshiftMirror

/// The panic `body` raises, if it raises one.
private func raised(_ body: () throws(Panic) -> Void) -> Panic? {
    do throws(Panic) {
        try body()
        return nil
    } catch let panic {
        return panic
    }
}

/// A closure that counts its calls, and drops of it uncalled, into `counts`.
private final class Counts {
    var calls = 0
    var drops = 0

    func maker() -> CellMaker<Void> {
        CellMaker(
            RydshiftMirror.Owning<Void>(
                { () throws(Panic) in self.calls += 1 },
                drop: { () throws(Panic) in self.drops += 1 }))
    }
}

private let poisonedMessage = Array("Once instance has previously been poisoned".utf8)

@Test(.stdLocations) func aOnceRunsItsClosureOnceAndDropsTheRestUncalled() throws {
    let once = Once()
    let counts = Counts()
    let at = Location(file: "once.rs", line: 1, column: 2)
    #expect(!once.isCompleted())
    try once.callOnce(counts.maker(), at: at)
    try once.callOnce(counts.maker(), at: at)
    #expect(once.isCompleted())
    #expect(counts.calls == 1)
    #expect(counts.drops == 1)
    try once.wait()
    once.waitForce()
    try once.callOnceForce(OnceForceMaker({ (_: OnceState) throws(Panic) in Issue.record("ran again") }))
}

@Test(.stdLocations) func aClosureThatPanicsPoisonsTheOnce() throws {
    let once = Once()
    let at = Location(file: "once.rs", line: 3, column: 4)
    let first = raised { () throws(Panic) in
        try once.callOnce(
            CellMaker({ () throws(Panic) in
                try Panics.raise(Str("first"), at: at)
            }),
            at: at)
    }
    #expect(first?.message == Array("first".utf8))
    #expect(!once.isCompleted())
    let counts = Counts()
    let refused = raised { () throws(Panic) in try once.callOnce(counts.maker(), at: at) }
    #expect(refused?.message == poisonedMessage)
    #expect(refused?.location == at)
    #expect(counts.calls == 0)
    #expect(counts.drops == 1)
    let waited = raised { () throws(Panic) in try once.wait() }
    #expect(waited?.message == poisonedMessage)
    #expect(waited?.location == StdLocations.current.library.onceWaitPoisoned)
    var told: OnceState?
    try once.callOnceForce(OnceForceMaker({ (state: OnceState) throws(Panic) in told = state }))
    #expect(told?.isPoisoned() == true)
    #expect(once.isCompleted())
    once.waitForce()
}

@Test(.stdLocations) func aForcedCallOfAFreshOnceIsToldItWasNotPoisoned() throws {
    let once = Once()
    var told: OnceState?
    try once.callOnceForce(OnceForceMaker({ (state: OnceState) throws(Panic) in told = state }))
    #expect(told?.isPoisoned() == false)
}

@Test(.stdLocations) func aOnceAndItsStateAreWrittenAsRustWritesThem() throws {
    #expect(try debugged(Once(), Once.Debug.self) == "Once { .. }")
    #expect(try debugged(OnceState(poisoned: true), OnceState.Debug.self) == "OnceState { poisoned: true }")
    #expect(try !Once.Default.default().isCompleted())
}
