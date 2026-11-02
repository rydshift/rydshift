import Dispatch
import class Foundation.Thread
import Testing

@testable import RydshiftMirror

/// Runs `body` on a thread of its own: what waits for it to end.
private func atomicThread(_ body: @escaping @Sendable () -> Void) -> DispatchGroup {
    let group = DispatchGroup()
    group.enter()
    Thread {
        body()
        group.leave()
    }.start()
    return group
}

/// What `write` writes, as text.
private func atomicText(_ write: @escaping (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    try text(Arguments([placeholder(0)], [Argument { formatter throws(Panic) in try write(formatter) }]))
}

@Test(.stdLocations) func anAtomicsArithmeticWraps() throws {
    let atomic = RustAtomic<UInt8>(255)
    #expect(atomic.fetchAdd(1, .Relaxed) == 255)
    #expect(try atomic.load(.SeqCst) == 0)
    #expect(atomic.fetchSub(1, .AcqRel) == 0)
    #expect(atomic.fetchNand(0b0000_1010, .Release) == 255)
    #expect(try atomic.load(.Acquire) == 0b1111_0101)
    #expect(atomic.fetchAnd(0b0000_1111, .SeqCst) == 0b1111_0101)
    #expect(atomic.fetchOr(0b1000_0000, .SeqCst) == 0b0000_0101)
    #expect(atomic.fetchXor(0b1000_0001, .SeqCst) == 0b1000_0101)
    #expect(atomic.swap(9, .Relaxed) == 0b0000_0100)
    #expect(atomic.intoInner() == 9)
}

@Test(.stdLocations) func anAtomicsExtremesCompareAsItsTypeDoes() throws {
    let signed = RustAtomic<Int16>(-3)
    #expect(signed.fetchMax(2, .Relaxed) == -3)
    #expect(signed.fetchMin(-7, .Relaxed) == 2)
    #expect(try signed.load(.Relaxed) == -7)
    let unsigned = RustAtomic<UInt>(3)
    #expect(unsigned.fetchMax(UInt.max, .SeqCst) == 3)
    #expect(unsigned.intoInner() == UInt.max)
}

@Test(.stdLocations) func aCompareExchangeGivesThePreviousValueOrTheCurrentOne() throws {
    let atomic = RustAtomic<Int32>(5)
    #expect(try atomic.compareExchange(5, 7, .AcqRel, .Acquire).okValue == 5)
    guard case .err(let current) = try atomic.compareExchangeWeak(5, 9, .Relaxed, .SeqCst) else {
        Issue.record("a compare-exchange of another value exchanged it")
        return
    }
    #expect(current == 7)
    #expect(try atomic.load(.SeqCst) == 7)
}

@Test(.stdLocations) func anUpdateAsksItsClosureUntilItGivesNothing() throws {
    let atomic = RustAtomic<UInt64>(3)
    let raised = try atomic.fetchUpdate(.SeqCst, .SeqCst) { (value: UInt64) throws(Panic) -> UInt64? in
        value < 5 ? value + 1 : nil
    }
    #expect(raised.okValue == 3)
    let refused = try atomic.tryUpdate(.Release, .Relaxed) { (value: UInt64) throws(Panic) -> UInt64? in nil }
    #expect(refused.errValue == 4)
    #expect(try atomic.update(.AcqRel, .Acquire) { (value: UInt64) throws(Panic) -> UInt64 in value * 2 } == 4)
    #expect(try atomic.load(.Relaxed) == 8)
}

@Test(.stdLocations) func anAtomicBoolsOperationsAreLogical() throws {
    let flag = RustAtomic<Bool>(true)
    #expect(flag.fetchNand(true, .SeqCst))
    #expect(try !flag.load(.SeqCst))
    #expect(!flag.fetchNot(.SeqCst))
    #expect(flag.fetchXor(true, .Relaxed))
    #expect(!flag.fetchOr(true, .Relaxed))
    #expect(flag.fetchAnd(false, .Relaxed))
    #expect(!flag.swap(true, .Relaxed))
    let place = flag.getMut()
    place.value = false
    #expect(!flag.intoInner())
}

@Test(.stdLocations) func anOrderingRustRefusesPanicsWithItsMessage() {
    let atomic = RustAtomic<Int>(1)
    #expect(
        panicMessage { () throws(Panic) in _ = try atomic.load(.Release) }
            == "there is no such thing as a release load")
    #expect(
        panicMessage { () throws(Panic) in _ = try atomic.load(.AcqRel) }
            == "there is no such thing as an acquire-release load")
    #expect(
        panicMessage { () throws(Panic) in try atomic.store(2, .Acquire) }
            == "there is no such thing as an acquire store")
    #expect(
        panicMessage { () throws(Panic) in try atomic.store(2, .AcqRel) }
            == "there is no such thing as an acquire-release store")
    #expect(
        panicMessage { () throws(Panic) in _ = try atomic.compareExchange(1, 2, .SeqCst, .Release) }
            == "there is no such thing as a release failure ordering")
    #expect(
        panicMessage { () throws(Panic) in _ = try atomic.compareExchange(1, 2, .SeqCst, .AcqRel) }
            == "there is no such thing as an acquire-release failure ordering")
    #expect(
        panicMessage { () throws(Panic) in
            _ = try atomic.fetchUpdate(.SeqCst, .Release) { (value: Int) throws(Panic) -> Int? in value }
        } == "there is no such thing as a release load")
    #expect(
        panicMessage { () throws(Panic) in try AtomicOrdering.fence(.Relaxed) }
            == "there is no such thing as a relaxed fence")
    #expect(
        panicMessage { () throws(Panic) in try AtomicOrdering.compilerFence(.Relaxed) }
            == "there is no such thing as a relaxed fence")
    #expect(panicMessage { () throws(Panic) in try AtomicOrdering.fence(.AcqRel) } == nil)
    #expect(atomic.intoInner() == 1)
}

@Test(.stdLocations) func threadsAddingToAnAtomicLoseNoAddition() {
    let total = RustAtomic<UInt64>(0)
    let threads = (0..<8).map { _ in
        atomicThread {
            for _ in 0..<2000 { _ = total.fetchAdd(1, .Relaxed) }
        }
    }
    for thread in threads { thread.wait() }
    #expect(total.intoInner() == 16000)
}

@Test(.stdLocations) func anAtomicIsWrittenAsTheValueItHolds() throws {
    let atomic = RustAtomic<Int32>(-4)
    #expect(
        try atomicText { formatter throws(Panic) in
            try RustAtomic<Int32>.Debug<Integer<Int32>.Debug>.fmt(atomic, formatter)
        } == "-4")
    #expect(try atomicText { formatter throws(Panic) in try AtomicOrdering.Debug.fmt(.AcqRel, formatter) } == "AcqRel")
}
