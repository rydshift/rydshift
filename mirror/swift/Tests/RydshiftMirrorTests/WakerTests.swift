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
        shared: try Rc<Task>.Clone.clone(shared, at: testPanicLocation), by: TaskWake.self, dropping: dropping)
    let again = Waker(
        shared: try Rc<Task>.Clone.clone(shared, at: testPanicLocation), by: TaskWake.self, dropping: dropping)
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

@Test(.stdLocations) func aRawWakerCallsTheProgramsTable() throws {
    final class Tables {
        var made: RawWakerVTable?
    }
    let events = Events()
    let tables = Tables()
    let noted = { (name: String) in
        FnPointer<RawWakerVTable.Waking>(Swift.UInt(name.count)) { _ throws(Panic) in events.seen.append(name) }
    }
    let table = RawWakerVTable(
        FnPointer(1) { (data: AnyObject?) throws(Panic) in
            events.seen.append("clone")
            guard let made = tables.made else { throw Panic("no table", at: testPanicLocation) }
            return RawWaker(data, made)
        }, noted("wake"), noted("wake_by_ref"), noted("dropped"))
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
    let clone = FnPointer<RawWakerVTable.Cloning>(1) { (data: AnyObject?) throws(Panic) in
        Waker(nil).raw
    }
    let ignored = FnPointer<RawWakerVTable.Waking>(2) { _ throws(Panic) in }
    let first = RawWakerVTable.promoted(clone, ignored, ignored, ignored)
    #expect(first === RawWakerVTable.promoted(clone, ignored, ignored, ignored))
    #expect(first !== RawWakerVTable(clone, ignored, ignored, ignored))
}

@Test(.stdLocations) func aWakerOfAFunctionCallsItWithoutHoldingAnything() throws {
    let events = Events()
    let waker = Waker(function: FnPointer(0x10) { () throws(Panic) in events.seen.append("called") })
    let clone = try Waker.Clone.clone(waker, at: testPanicLocation)
    #expect(waker.willWake(clone))
    try waker.wake()
    try clone.wakeOwned()
    #expect(events.seen == ["called", "called"])
}
