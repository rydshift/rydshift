import Dispatch
import class Foundation.Thread
import Testing

@testable import RydshiftMirror

/// Runs `body` on a thread of its own: what waits for it to end.
private func waitingThread(_ body: @escaping @Sendable () throws(Panic) -> Void) -> DispatchGroup {
    let group = DispatchGroup()
    group.enter()
    Thread {
        do throws(Panic) {
            try body()
        } catch let panic {
            Issue.record("a waiting thread panicked: \(Swift.String(decoding: panic.message, as: UTF8.self))")
        }
        group.leave()
    }.start()
    return group
}

/// What `write` writes, as text.
private func waitingText(_ write: @escaping (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    try text(Arguments([placeholder(0)], [Argument { formatter throws(Panic) in try write(formatter) }]))
}

/// A value under a mutex and the condition variable its threads wait on.
private final class WaitedValue: @unchecked Sendable {
    // The mutex is what every thread reads and writes the value through.
    let mutex = Mutex<Int32>(0)
    let condvar = Condvar()
}

@Test(.stdLocations) func oneThreadOfEachGenerationOfABarrierLeads() throws {
    let barrier = Barrier(5)
    let (sender, receiver) = Receiver<Bool>.channel()
    var threads: [DispatchGroup] = []
    for _ in 0..<5 {
        let mine = sender.cloned()
        threads.append(
            waitingThread { () throws(Panic) in
                _ = mine.send(barrier.wait().isLeader())
                try mine.drop()
            })
    }
    try sender.drop()
    var leaders = 0
    var arrived = 0
    let results = receiver.iter()
    while let leader = try results.next() {
        arrived += 1
        if leader { leaders += 1 }
    }
    for thread in threads { thread.wait() }
    #expect(arrived == 5)
    #expect(leaders == 1)
    try receiver.drop()
    #expect(Barrier(0).wait().isLeader())
    let alone = Barrier(1).wait()
    #expect(
        try waitingText { formatter throws(Panic) in try BarrierWaitResult.Debug.fmt(alone, formatter) }
            == "BarrierWaitResult { is_leader: true }")
    #expect(try waitingText { formatter throws(Panic) in try Barrier.Debug.fmt(barrier, formatter) } == "Barrier { .. }")
}

@Test(.stdLocations) func aWaiterWakesOnceAnotherThreadChangesWhatItWaitsFor() throws {
    let shared = WaitedValue()
    let setter = waitingThread { () throws(Panic) in
        let held = try shared.mutex.lock().okValue
        held.place.value = 41
        held.drop()
        shared.condvar.notifyAll()
    }
    var held = try shared.mutex.lock().okValue
    while held.value == 0 {
        held = try shared.condvar.wait(held).okValue
    }
    #expect(held.value == 41)
    held.drop()
    setter.wait()
}

@Test(.stdLocations) func aWaitWhileWaitsUntilItsConditionFails() throws {
    let shared = WaitedValue()
    let setter = waitingThread { () throws(Panic) in
        for _ in 0..<3 {
            let held = try shared.mutex.lock().okValue
            held.place.value += 1
            held.drop()
            shared.condvar.notifyOne()
        }
    }
    let held = try shared.condvar.waitWhile(try shared.mutex.lock().okValue) {
        (value: MutRef<Int32>) throws(Panic) -> Swift.Bool in value.value < 3
    }.okValue
    #expect(held.value == 3)
    held.drop()
    setter.wait()
}

@Test(.stdLocations) func aTimedWaitEndsForItsTime() throws {
    let shared = WaitedValue()
    let (held, result) = try shared.condvar.waitTimeout(try shared.mutex.lock().okValue, RustDuration.fromMillis(5)).okValue
    #expect(result.timedOut())
    #expect(
        try waitingText { formatter throws(Panic) in try WaitTimeoutResult.Debug.fmt(result, formatter) }
            == "WaitTimeoutResult(true)")
    let (unchanged, waited) = try shared.condvar.waitTimeoutWhile(held, RustDuration.fromMillis(5)) {
        (value: MutRef<Int32>) throws(Panic) -> Swift.Bool in value.value == 0
    }.okValue
    #expect(waited.timedOut())
    let (_, untimed) = try shared.condvar.waitTimeoutWhile(unchanged, RustDuration.fromMillis(5)) {
        (value: MutRef<Int32>) throws(Panic) -> Swift.Bool in value.value != 0
    }.okValue
    #expect(!untimed.timedOut())
    unchanged.drop()
}

@Test(.stdLocations) func aConditionVariableWaitedWithTwoMutexesPanics() throws {
    let shared = WaitedValue()
    let other = Mutex<Int32>(1)
    let (first, _) = try shared.condvar.waitTimeout(try shared.mutex.lock().okValue, RustDuration.fromMillis(1)).okValue
    first.drop()
    let second = try other.lock().okValue
    #expect(
        panicMessage { () throws(Panic) in _ = try shared.condvar.wait(second) }
            == "attempted to use a condition variable with two mutexes")
    // The panic dropped the guard as it unwound, which poisoned its mutex.
    guard case .err(.poisoned(let poisoned)) = other.tryLock() else {
        Issue.record("a guard a wait panicked with was not dropped as the panic unwound")
        return
    }
    poisoned.intoInner().drop()
}
