import Dispatch
import class Foundation.Thread
import Testing

@testable import RydshiftMirror

/// Runs `body` on a thread of its own: what waits for it to end.
private func wideAtomicThread(_ body: @escaping @Sendable () -> Void) -> DispatchGroup {
    let group = DispatchGroup()
    group.enter()
    Thread {
        body()
        group.leave()
    }.start()
    return group
}

@Test(.stdLocations) func aWideAtomicsArithmeticWrapsPastEitherEnd() throws {
    let atomic = RustAtomic<UInt128>(UInt128.max - 1)
    #expect(atomic.fetchAdd(3, .SeqCst) == UInt128.max - 1)
    #expect(try atomic.load(.SeqCst) == 1)
    #expect(atomic.fetchSub(2, .Relaxed) == 1)
    #expect(try atomic.load(.Acquire) == UInt128.max)
    #expect(atomic.fetchAnd(UInt128(UInt64.max) << 64, .AcqRel) == UInt128.max)
    #expect(atomic.fetchNand(UInt128(1) << 127, .Release) == UInt128(UInt64.max) << 64)
    #expect(atomic.fetchOr(1, .SeqCst) == ~(UInt128(1) << 127))
    #expect(atomic.fetchXor(UInt128.max, .SeqCst) == ~(UInt128(1) << 127))
    #expect(atomic.swap(9, .Relaxed) == UInt128(1) << 127)
    #expect(atomic.intoInner() == 9)
}

@Test(.stdLocations) func aWideAtomicsExtremesFollowItsSign() throws {
    let atomic = RustAtomic<Int128>(-5)
    #expect(atomic.fetchMax(-9, .SeqCst) == -5)
    #expect(atomic.fetchMax(3, .SeqCst) == -5)
    #expect(atomic.fetchMin(Int128.min, .Relaxed) == 3)
    #expect(atomic.fetchSub(1, .Relaxed) == Int128.min)
    #expect(try atomic.load(.Relaxed) == Int128.max)
    #expect(atomic.fetchMin(-(Int128(1) << 100), .SeqCst) == Int128.max)
    #expect(atomic.intoInner() == -(Int128(1) << 100))
}

@Test(.stdLocations) func aWideCompareExchangeGivesThePreviousValueOrTheCurrentOne() throws {
    let atomic = RustAtomic<UInt128>(UInt128(1) << 100)
    guard case .ok(let previous) = try atomic.compareExchange(UInt128(1) << 100, 7, .AcqRel, .Acquire) else {
        Issue.record("a compare-exchange of the value it held failed")
        return
    }
    #expect(previous == UInt128(1) << 100)
    guard case .err(let current) = try atomic.compareExchange(UInt128(1) << 100, 9, .SeqCst, .Relaxed) else {
        Issue.record("a compare-exchange of another value exchanged it")
        return
    }
    #expect(current == 7)
    let raised = try atomic.fetchUpdate(.SeqCst, .SeqCst) { (value: UInt128) throws(Panic) -> UInt128? in
        value < 1000 ? value << 120 : nil
    }
    guard case .ok(let updated) = raised else {
        Issue.record("an update whose closure gave a value did not store it")
        return
    }
    #expect(updated == 7)
    let refused = try atomic.fetchUpdate(.SeqCst, .Acquire) { (value: UInt128) throws(Panic) -> UInt128? in
        value < 1000 ? value << 120 : nil
    }
    guard case .err(let kept) = refused else {
        Issue.record("an update whose closure gave nothing stored a value")
        return
    }
    #expect(kept == UInt128(7) << 120)
}

@Test(.stdLocations) func threadsAddingToAWideAtomicCarryIntoItsHighHalf() {
    let total = RustAtomic<UInt128>(0)
    let threads = (0..<8).map { _ in
        wideAtomicThread {
            for _ in 0..<2000 { _ = total.fetchAdd(UInt128(UInt64.max), .Relaxed) }
        }
    }
    for thread in threads { thread.wait() }
    #expect(total.intoInner() == UInt128(UInt64.max) * 16000)
}
