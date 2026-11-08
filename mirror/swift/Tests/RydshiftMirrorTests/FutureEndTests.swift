import Testing

@testable import RydshiftMirror

/// The panic a poll of `future` threw, or nil where it gave a value.
private func panicOfPoll(_ future: Future<Int32>) -> Panic? {
    do throws(Panic) {
        _ = try future.poll(Context(fromWaker: Waker.noop))
        return nil
    } catch let panic {
        return panic
    }
}

/// What Rust's payload of a panic's text is: a `&'static str` or a `String`.
private enum PanicTextPayload {
    case literal
    case formatted
}

/// Whether `panic` is of `text`, carried as `payload` says.
private func panicMatches(_ panic: Panic?, with text: Swift.String, as payload: PanicTextPayload) -> Swift.Bool {
    guard let panic, panic.message == Array(text.utf8) else { return false }
    switch (payload, panic.payload) {
    case (.literal, .literal), (.formatted, .formatted):
        return true
    case (.literal, .formatted), (.literal, .value), (.formatted, .literal), (.formatted, .value):
        return false
    }
}

/// A future of the program's that panics on its first poll and is ready on each after, with the
/// count of its polls.
private enum PanicsOnItsFirstPoll: FutureWitness {
    typealias Value = Int32
    typealias Output = Int32

    static func poll(_ future: MutRef<Int32>, _ context: Context) throws(Panic) -> Poll<Int32> {
        future.value += 1
        if future.value == 1 {
            throw Panic("first poll", at: testPanicLocation)
        }
        return .ready(future.value)
    }
}

private enum CountsPolls: FutureWitness {
    typealias Value = Int32
    typealias Output = Int32

    static func poll(_ future: MutRef<Int32>, _ context: Context) throws(Panic) -> Poll<Int32> {
        future.value += 1
        return .ready(future.value)
    }
}

@Test(.stdLocations) func anAsyncBodyThatPanickedIsPoisoned() throws {
    var dropped: [Swift.String] = []
    let future = Future<Int32>.stepping(owned: { () throws(Panic) in dropped.append("owned") }) {
        (_: Resumption) throws(Panic) -> StepEnd<Int32> in
        throw Panic("body", at: testPanicLocation)
    }
    #expect(panicOfPoll(future)?.message == Array("body".utf8))
    #expect(dropped == ["owned"])
    // Each poll after it panics as Rust's poisoned coroutine does, and its drop drops nothing.
    #expect(panicMatches(panicOfPoll(future), with: "`async fn` resumed after panicking", as: .literal))
    #expect(panicMatches(panicOfPoll(future), with: "`async fn` resumed after panicking", as: .literal))
    try future.drop()
    #expect(dropped == ["owned"])
}

@Test(.stdLocations) func anAsyncBodyPolledAfterItGaveItsOutputPanics() throws {
    let future = Future<Int32>.stepping(owned: { () throws(Panic) in }) {
        (_: Resumption) throws(Panic) -> StepEnd<Int32> in
        .ready(5)
    }
    #expect(try future.poll(Context(fromWaker: Waker.noop)).readyValue == 5)
    #expect(panicMatches(panicOfPoll(future), with: "`async fn` resumed after completion", as: .literal))
}

@Test(.stdLocations) func aReadyFuturePolledAgainPanicsAsOptionExpectDoes() throws {
    let ready = Future.ready(Int32(3))
    #expect(try ready.poll(Context(fromWaker: Waker.noop)).readyValue == 3)
    #expect(panicMatches(panicOfPoll(ready), with: "`Ready` polled after completion", as: .formatted))
}

@Test(.stdLocations) func aBoxedFutureOfTheProgramsIsPolledAgainWhateverItGave() throws {
    var dropped: [Int32] = []
    let future = Future.boxing(PanicsOnItsFirstPoll.self, 0, dropping: { (value: Int32) throws(Panic) in
        dropped.append(value)
    })
    let context = Context(fromWaker: Waker.noop)
    #expect(panicOfPoll(future)?.message == Array("first poll".utf8))
    #expect(dropped.isEmpty)
    #expect(try future.poll(context).readyValue == 2)
    #expect(try future.poll(context).readyValue == 3)
    #expect(dropped.isEmpty)
    try future.drop()
    try future.drop()
    #expect(dropped == [3])
}

@Test(.stdLocations) func aLentFuturePollsItsOriginalPlaceAndDoesNotDropIt() throws {
    var value = Int32(0)
    let place = MutRef(get: { value }, set: { written in value = written })
    let future = Future.lending(CountsPolls.self, place)
    #expect(try future.poll(Context(fromWaker: Waker.noop)).readyValue == 1)
    try future.drop()
    #expect(value == 1)
    try Future<Int32>.observing(value).drop()
    #expect(value == 1)
}
