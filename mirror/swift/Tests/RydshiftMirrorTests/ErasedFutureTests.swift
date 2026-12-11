import Testing

@testable import RydshiftMirror

// The erased witness of `Future` of a value generic code holds as `Any`: each poll forwards to
// the impl's, which advances the value in its place.

/// A future that is pending until it has been polled `left` times, then gives what it counted.
private struct Countdown {
    var left: UInt8
    var polls: UInt16
}

private enum CountdownFuture: FutureWitness {
    typealias Value = Countdown
    typealias Output = UInt16
    static func poll(_ future: MutRef<Countdown>, _ context: Context) throws(Panic) -> Poll<UInt16> {
        future.value.polls += 1
        guard future.value.left == 0 else {
            future.value.left -= 1
            return .pending
        }
        return .ready(future.value.polls)
    }
}

private enum ErasedCountdownFuture: ErasedFuture {
    typealias Value = Any
    typealias Output = UInt16
    static var erased: any FutureWitness.Type { CountdownFuture.self }
}

@Test func anErasedFuturePollsTheImplsInItsPlace() throws {
    var place: Any = Countdown(left: 2, polls: 0)
    let lent = MutRef(get: { place }, set: { (written: Any) in place = written })
    let context = Context(fromWaker: Waker.noop)
    #expect(try ErasedCountdownFuture.poll(lent, context).isPending)
    #expect(try ErasedCountdownFuture.poll(lent, context, at: testPanicLocation).isPending)
    guard case .ready(let polls) = try ErasedCountdownFuture.poll(lent, context) else {
        Issue.record("a future the impl finishes")
        return
    }
    #expect(polls == 3)
    #expect((place as? Countdown)?.polls == 3)
}
