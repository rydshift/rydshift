// `std::task::Waker` over each thing it is made of: a raw waker, an `Arc` and a function pointer.

import Testing

@testable import RydshiftMirror

private final class Events {
    var seen: [String] = []
}

private struct Task {
    let events: Events
}

/// An impl that writes `wake` alone: the trait's `wake_by_ref` wakes a clone.
private enum TaskWake: WakeWitness {
    static func wake(_ waker: Rc<Task>) throws(Panic) {
        waker.value.events.seen.append("woken of \(Rc<Task>.strongCount(waker))")
        try waker.release()
    }
}

@Test(.stdLocations) func aWakerOfAnArcWakesWhatItSharesAndDropsItLast() throws {
    let events = Events()
    let shared = Rc(Task(events: events))
    let dropping = { (value: Task) throws(Panic) in value.events.seen.append("dropped") }
    let waker = Waker(
        shared: try Rc<Task>.Clone.clone(shared, at: testPanicLocation), by: TaskWake.self, cloned: .another, dropping: dropping)
    let again = Waker(
        shared: try Rc<Task>.Clone.clone(shared, at: testPanicLocation), by: TaskWake.self, cloned: .another, dropping: dropping)
    #expect(waker.willWake(again))
    let clone = try Waker.Clone.clone(waker, at: testPanicLocation)
    #expect(!waker.willWake(clone))
    #expect(clone.willWake(try Waker.Clone.clone(clone, at: testPanicLocation)))
    #expect(Rc<Task>.strongCount(shared) == 5)
    try waker.wake()
    try waker.wakeOwned()
    #expect(events.seen == ["woken of 6", "woken of 5"])
    try shared.release(dropping)
    try again.drop()
    try clone.drop()
    #expect(events.seen == ["woken of 6", "woken of 5"])
    try clone.drop()
    #expect(events.seen == ["woken of 6", "woken of 5", "dropped"])
}

@Test(.stdLocations) func aLocalWakerOfAnRcWillWakeWithItsClonesAndCloneFromDropsWhatItReplaces() throws {
    let events = Events()
    let shared = Rc(Task(events: events))
    let dropping = { (value: Task) throws(Panic) in value.events.seen.append("dropped") }
    let local = try LocalWakerOfShared<TaskWake, NoGlue<Task>>.from(
        try Rc<Task>.Clone.clone(shared, at: testPanicLocation))
    let clone = try Waker.Clone.clone(local, at: testPanicLocation)
    #expect(clone.willWake(local))
    var slot = Waker(shared: shared, by: TaskWake.self, cloned: .same, dropping: dropping)
    try Waker.Clone.cloneFrom(&slot, clone, at: testPanicLocation)
    #expect(slot.willWake(clone))
    try Waker.Clone.cloneFrom(&slot, Waker.noop, at: testPanicLocation)
    // The noop waker's clone has the library's table, which a cargo build keeps apart from the one
    // `Waker::noop` gives.
    #expect(!slot.willWake(Waker.noop))
    #expect(slot.willWake(try Waker.Clone.clone(Waker.noop, at: testPanicLocation)))
    #expect(Rc<Task>.strongCount(shared) == 2)
    try local.drop()
    try clone.drop()
    #expect(events.seen.isEmpty)
}

/// The table a raw waker's clone gives, once it is made.
private final class Tables {
    var made: RawWakerVTable?
}

@Test(.stdLocations) func aRawWakerCallsTheProgramsTable() throws {
    let events = Events()
    let tables = Tables()
    func noted(_ name: String) -> FnPointer<RawWakerVTable.Waking> {
        func note(_ data: AnyObject?) throws(Panic) { events.seen.append(name) }
        return FnPointer(Swift.UInt(name.count), note)
    }
    func cloned(_ data: AnyObject?) throws(Panic) -> RawWaker {
        events.seen.append("clone")
        guard let made = tables.made else { throw Panic("no table", at: testPanicLocation) }
        return RawWaker(data, made)
    }
    let table = RawWakerVTable(FnPointer(1, cloned), noted("wake"), noted("wake_by_ref"), noted("dropped"))
    tables.made = table
    let waker = Waker(raw: RawWaker(nil, table))
    let clone = try Waker.Clone.clone(waker, at: testPanicLocation)
    #expect(waker.willWake(clone))
    try waker.wake()
    try clone.wakeOwned()
    try waker.drop()
    #expect(events.seen == ["clone", "wake_by_ref", "wake", "dropped"])
    #expect(try RawWaker.PartialEq.eq(RawWaker(nil, table), waker.raw, at: testPanicLocation))
}

@Test(.stdLocations) func aTableOfAConstantIsOneTable() {
    let cloning: RawWakerVTable.Cloning = { (_: AnyObject?) throws(Panic) in Waker(nil).raw }
    let ignoring: RawWakerVTable.Waking = { (_: AnyObject?) throws(Panic) in }
    let clone = FnPointer(1, cloning)
    let ignored = FnPointer(2, ignoring)
    let first = RawWakerVTable.promoted(clone, ignored, ignored, ignored)
    #expect(first === RawWakerVTable.promoted(clone, ignored, ignored, ignored))
    #expect(first !== RawWakerVTable(clone, ignored, ignored, ignored))
}

@Test(.stdLocations) func aWakerOfAFunctionCallsItWithoutHoldingAnything() throws {
    let events = Events()
    let called: () throws(Panic) -> Void = { () throws(Panic) in events.seen.append("called") }
    let waker = Waker(function: FnPointer(0x10, called))
    let clone = try Waker.Clone.clone(waker, at: testPanicLocation)
    #expect(waker.willWake(clone))
    try waker.wake()
    try clone.wakeOwned()
    #expect(events.seen == ["called", "called"])
}
