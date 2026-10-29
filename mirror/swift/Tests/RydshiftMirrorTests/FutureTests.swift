import Synchronization
import Testing

@testable import RydshiftMirror

/// A body that suspends once, as a state machine of two states, recording what it does.
final class Stepped {
    var events: [String] = []
    var state = 0

    func future() -> Future<Int32> {
        Future { (resumed: Resumption) throws(Panic) -> Poll<Int32> in
            if case .dropped = resumed {
                self.events.append("unwound at \(self.state)")
                throw Panic.droppedFuture
            }
            switch self.state {
            case 0:
                self.events.append("started")
                self.state = 1
                return .pending
            default:
                self.events.append("resumed")
                return .ready(7)
            }
        } dropUnstarted: { () throws(Panic) in
            self.events.append("dropped unstarted")
        }
    }
}

@Test func aFutureStepsItsBodyOncePerPoll() throws {
    let stepped = Stepped()
    let future = stepped.future()
    #expect(stepped.events.isEmpty)
    let context = Context(fromWaker: Waker.noop)
    #expect(try future.poll(context).isPending)
    guard case .ready(let value) = try future.poll(context) else {
        Issue.record("a second poll is ready")
        return
    }
    #expect(value == 7)
    #expect(stepped.events == ["started", "resumed"])
    // A poll after it was ready panics, and its drop holds nothing.
    #expect(throws: Panic.self) { try future.poll(context) }
    try future.drop()
    #expect(stepped.events == ["started", "resumed"])
}

@Test func aFutureDroppedUnstartedDropsWhatItTook() throws {
    let stepped = Stepped()
    try stepped.future().drop()
    #expect(stepped.events == ["dropped unstarted"])
}

@Test func aFutureDroppedSuspendedUnwindsFromWhereItStopped() throws {
    let stepped = Stepped()
    let future = stepped.future()
    #expect(try future.poll(Context(fromWaker: Waker.noop)).isPending)
    try future.drop()
    #expect(stepped.events == ["started", "unwound at 1"])
    try future.drop()
    #expect(stepped.events == ["started", "unwound at 1"])
}

@Test func aDestructorThatPanicsAsAFutureDropsPanicsOutOfTheDrop() throws {
    let future = Future<Int32> { (resumed: Resumption) throws(Panic) -> Poll<Int32> in
        guard case .dropped = resumed else { return .pending }
        throw Panics.unwound(Panic.droppedFuture) { () throws(Panic) in throw Panic("destructor") }
    }
    #expect(try future.poll(Context(fromWaker: Waker.noop)).isPending)
    #expect(throws: Panic.self) { try future.drop() }
}

@Test func aReadyFutureGivesItsValueOnce() throws {
    let ready = Future.ready(Int32(3))
    #expect(try ready.drive() == 3)
    #expect(throws: Panic.self) { try ready.poll(Context(fromWaker: Waker.noop)) }
}

@Test func aWakerWakesWhoeverPollsItsTask() {
    final class Woken: Sendable {
        let count = Atomic<Int>(0)
    }
    let woken = Woken()
    let waker = Waker { woken.count.add(1, ordering: .relaxed) }
    Context(fromWaker: waker).waker.wake()
    Waker.noop.wake()
    #expect(woken.count.load(ordering: .relaxed) == 1)
}

/// A stepped body that suspends once, recording when what it took is dropped.
final class Owning {
    var events: [String] = []

    func future(panics: Bool) -> Future<Int32> {
        var step: (Resumption) throws(Panic) -> StepEnd<Int32> = { _ throws(Panic) in .pending }
        step = { (resumed: Resumption) throws(Panic) -> StepEnd<Int32> in
            self.events.append("started")
            step = { (resumed: Resumption) throws(Panic) -> StepEnd<Int32> in
                guard case .polled = resumed else { throw Panic.droppedFuture }
                if panics { throw Panic("body") }
                return .ready(1)
            }
            return .pending
        }
        return Future.stepping(owned: { () throws(Panic) in self.events.append("owned dropped") }) {
            (resumed: Resumption) throws(Panic) -> StepEnd<Int32> in try step(resumed)
        }
    }
}

@Test func whatAnAsyncBodyTookIsDroppedOnceItEnds() throws {
    let context = Context(fromWaker: Waker.noop)
    let ended = Owning()
    let future = ended.future(panics: false)
    #expect(try future.poll(context).isPending)
    #expect(try future.poll(context).isReady)
    try future.drop()
    #expect(ended.events == ["started", "owned dropped"])

    let unstarted = Owning()
    try unstarted.future(panics: false).drop()
    #expect(unstarted.events == ["owned dropped"])

    let suspended = Owning()
    let dropped = suspended.future(panics: false)
    #expect(try dropped.poll(context).isPending)
    try dropped.drop()
    #expect(suspended.events == ["started", "owned dropped"])

    let panicked = Owning()
    let panicking = panicked.future(panics: true)
    #expect(try panicking.poll(context).isPending)
    #expect(throws: Panic.self) { try panicking.poll(context) }
    #expect(panicked.events == ["started", "owned dropped"])
}
