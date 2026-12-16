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

@Test(.stdLocations) func aFutureStepsItsBodyOncePerPoll() throws {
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

@Test(.stdLocations) func aFutureDroppedUnstartedDropsWhatItTook() throws {
    let stepped = Stepped()
    try stepped.future().drop()
    #expect(stepped.events == ["dropped unstarted"])
}

@Test(.stdLocations) func aFutureDroppedSuspendedUnwindsFromWhereItStopped() throws {
    let stepped = Stepped()
    let future = stepped.future()
    #expect(try future.poll(Context(fromWaker: Waker.noop)).isPending)
    try future.drop()
    #expect(stepped.events == ["started", "unwound at 1"])
    try future.drop()
    #expect(stepped.events == ["started", "unwound at 1"])
}

@Test(.stdLocations) func aDestructorThatPanicsAsAFutureDropsPanicsOutOfTheDrop() throws {
    let future = Future<Int32> { (resumed: Resumption) throws(Panic) -> Poll<Int32> in
        guard case .dropped = resumed else { return .pending }
        throw Panics.unwound(Panic.droppedFuture) { () throws(Panic) in throw Panic("destructor", at: testPanicLocation) }
    }
    #expect(try future.poll(Context(fromWaker: Waker.noop)).isPending)
    #expect(throws: Panic.self) { try future.drop() }
}

@Test(.stdLocations) func aReadyFutureGivesItsValueOnce() throws {
    let ready = Future.ready(Int32(3))
    #expect(try ready.poll(Context(fromWaker: Waker.noop)).readyValue == 3)
    #expect(throws: Panic.self) { try ready.poll(Context(fromWaker: Waker.noop)) }
}

@Test(.stdLocations) func aWakerWakesWhoeverPollsItsTask() throws {
    final class Woken: Sendable {
        let count = Atomic<Int>(0)
    }
    let woken = Woken()
    let waker = Waker { woken.count.add(1, ordering: .relaxed) }
    try Context(fromWaker: waker).waker.wake()
    try Waker.noop.wake()
    #expect(woken.count.load(ordering: .relaxed) == 1)
}

@Test(.stdLocations) func aWakerOfAClosureDropsItWithItsLastClone() throws {
    var events: [String] = []
    let waker = Waker(
        calling: { () throws(Panic) in events.append("woken") },
        dropping: { _ throws(Panic) in events.append("dropped") })
    let clone = try Waker.Clone.clone(waker, at: testPanicLocation)
    try waker.wake()
    try waker.wakeOwned()
    #expect(events == ["woken", "woken"])
    try clone.drop()
    #expect(events == ["woken", "woken", "dropped"])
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
                if panics { throw Panic("body", at: testPanicLocation) }
                return .ready(1)
            }
            return .pending
        }
        return Future.stepping(owned: { () throws(Panic) in self.events.append("owned dropped") }) {
            (resumed: Resumption) throws(Panic) -> StepEnd<Int32> in try step(resumed)
        }
    }
}

@Test(.stdLocations) func whatAnAsyncBodyTookIsDroppedOnceItEnds() throws {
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

/// A future of the program's that is ready on its second poll, counting its polls in its value.
enum Counting: FutureWitness {
    typealias Value = Int32
    typealias Output = Int32

    static func poll(_ future: MutRef<Int32>, _ context: Context) throws(Panic) -> Poll<Int32> {
        future.value += 1
        return future.value >= 2 ? .ready(future.value) : .pending
    }
}

@Test(.stdLocations) func aPolledValueIsDroppedOnceItIsReady() throws {
    var dropped: [Int32] = []
    let future = Future.polling(Counting.self, 0, dropping: { (value: Int32) throws(Panic) in dropped.append(value) })
    let context = Context(fromWaker: Waker.noop)
    #expect(try future.poll(context).isPending)
    #expect(dropped.isEmpty)
    #expect(try future.poll(context).readyValue == 2)
    #expect(dropped == [2])
    try future.drop()
    #expect(dropped == [2])
}

@Test(.stdLocations) func aPolledValueIsDroppedWithItsFuture() throws {
    var dropped: [Int32] = []
    let started = Future.polling(Counting.self, 0, dropping: { (value: Int32) throws(Panic) in dropped.append(value) })
    #expect(try started.poll(Context(fromWaker: Waker.noop)).isPending)
    try started.drop()
    #expect(dropped == [1])
    let unstarted = Future.polling(Counting.self, 5, dropping: { (value: Int32) throws(Panic) in dropped.append(value) })
    try unstarted.drop()
    #expect(dropped == [1, 5])
}

@Test(.stdLocations) func aPlacedFutureIsPolledAndDroppedInItsPlace() throws {
    var held: Int32 = 0
    var dropped: [Int32] = []
    let place = MutRef(get: { held }, set: { (written: Int32) in held = written })
    let future = Future.placing(Counting.self, place, dropping: { (value: Int32) throws(Panic) in dropped.append(value) })
    #expect(try future.poll(Context(fromWaker: Waker.noop)).isPending)
    #expect(held == 1)
    try future.drop()
    #expect(dropped == [1])
}

@Test func aBoxedFutureMadeAnObjectKeepsTheLayoutItWasMadeWith() {
    let boxed = Box(Stepped().future())
    let made = boxed.laid(RustLayout(size: 24, align: 8))
    #expect(made === boxed)
    #expect(made.value.rustLayout() == RustLayout(size: 24, align: 8))
}
