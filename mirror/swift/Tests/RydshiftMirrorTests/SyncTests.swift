import Testing

@testable import RydshiftMirror

private func debugged(_ mutex: Mutex<Int32>, alternate: Bool = false) throws -> Swift.String {
    let argument = Argument { formatter throws(Panic) in
        try Mutex<Int32>.Debug<Integer<Int32>.Debug>.fmt(mutex, formatter)
    }
    return try text(Arguments([placeholder(0, alternate: alternate)], [argument]))
}

/// A `Debug` that panics, as a program's may.
private enum Failing: DebugWitness {
    typealias Value = Int32

    static func fmt(_ value: Int32, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Panics.raise("failed to format")
    }
}

@Test func aMutexIsWrittenWithWhatItHoldsUnlessItIsLocked() throws {
    let mutex = Mutex(Int32(7))
    #expect(try debugged(mutex) == "Mutex { data: 7, poisoned: false, .. }")
    #expect(try debugged(mutex, alternate: true) == "Mutex {\n    data: 7,\n    poisoned: false,\n    ..\n}")
    let guarded = try mutex.lock().okValue
    #expect(try debugged(mutex) == "Mutex { data: \"<locked>\", poisoned: false, .. }")
    guard case .err(let error) = mutex.tryLock() else {
        Issue.record("a held mutex was locked again")
        return
    }
    let written = Argument { formatter throws(Panic) in
        try TryLockError<MutexGuard<Int32>>.Debug.fmt(error, formatter)
    }
    let shown = Argument { formatter throws(Panic) in
        try TryLockError<MutexGuard<Int32>>.Display.fmt(error, formatter)
    }
    #expect(try text(Arguments([placeholder(0)], [written])) == "\"WouldBlock\"")
    #expect(try text(Arguments([placeholder(0)], [shown])) == "try_lock failed because the operation would block")
    #expect(
        panicMessage { () throws(Panic) in _ = try mutex.lock() }
            == "rydshift: re-entrant Mutex::lock would deadlock")
    guarded.place.value = 8
    guarded.drop()
    #expect(try mutex.lock().okValue.value == 8)
}

@Test func aGuardDroppedAsAPanicUnwindsPoisonsItsMutex() throws {
    let mutex = Mutex(Int32(4))
    let guarded = try mutex.lock().okValue
    Panics.unwinding(Panic("boom")) { () throws(Panic) in
        #expect(Panics.panicking)
        guarded.drop()
    }
    #expect(!Panics.panicking)
    #expect(try debugged(mutex) == "Mutex { data: 4, poisoned: true, .. }")
    guard case .err(let poisoned) = try mutex.lock() else {
        Issue.record("a poisoned mutex was locked without its error")
        return
    }
    let written = Argument { formatter throws(Panic) in
        try PoisonError<MutexGuard<Int32>>.Debug.fmt(poisoned, formatter)
    }
    let shown = Argument { formatter throws(Panic) in
        try PoisonError<MutexGuard<Int32>>.Display.fmt(poisoned, formatter)
    }
    #expect(try text(Arguments([placeholder(0)], [written])) == "PoisonError { .. }")
    #expect(try text(Arguments([placeholder(0)], [shown])) == "poisoned lock: another task failed inside")
    #expect(poisoned.intoInner().value == 4)
    poisoned.intoInner().drop()
    #expect(!mutex.intoInner().isOk)
}

@Test func aGuardGivenAsAPanicUnwindsPoisonsNothing() throws {
    let mutex = Mutex(Int32(1))
    Panics.unwinding(Panic("boom")) { () throws(Panic) in
        let guarded = try mutex.lock().okValue
        guarded.drop()
    }
    #expect(mutex.intoInner().isOk)
    #expect(mutex.getMut().isOk)
}

@Test func aMutexWhoseValuePanicsAsItIsWrittenIsPoisoned() throws {
    let mutex = Mutex(Int32(2))
    let failed = panicMessage { () throws(Panic) in
        let argument = Argument { formatter throws(Panic) in
            try Mutex<Int32>.Debug<Failing>.fmt(mutex, formatter)
        }
        _ = try Arguments([placeholder(0)], [argument]).written()
    }
    #expect(failed == "failed to format")
    #expect(try debugged(mutex) == "Mutex { data: 2, poisoned: true, .. }")
}

@Test func anRwLockReadsTogetherAndWritesAlone() throws {
    let lock = RwLock(Int32(3))
    let debugged = { () throws -> Swift.String in
        let argument = Argument { formatter throws(Panic) in
            try RwLock<Int32>.Debug<Integer<Int32>.Debug>.fmt(lock, formatter)
        }
        return try text(Arguments([placeholder(0)], [argument]))
    }
    let first = try lock.read().okValue
    let second = try lock.read().okValue
    #expect(try debugged() == "RwLock { data: 3, poisoned: false, .. }")
    #expect(
        panicMessage { () throws(Panic) in _ = try lock.write() } == "rydshift: RwLock::write would deadlock")
    first.drop()
    second.drop()
    let writing = try lock.write().okValue
    #expect(try debugged() == "RwLock { data: <locked>, poisoned: false, .. }")
    #expect(panicMessage { () throws(Panic) in _ = try lock.read() } == "rydshift: RwLock::read would deadlock")
    writing.place.value = 5
    Panics.unwinding(Panic("boom")) { () throws(Panic) in writing.drop() }
    #expect(try debugged() == "RwLock { data: 5, poisoned: true, .. }")
}

@Test func aStructOfNoFieldsEndsNonExhaustively() throws {
    let argument = Argument { formatter throws(Panic) in
        try DebugStruct(formatter, Str("Empty")).finishNonExhaustive()
    }
    #expect(try text(Arguments([placeholder(0)], [argument])) == "Empty { .. }")
    #expect(try text(Arguments([placeholder(0, alternate: true)], [argument])) == "Empty { .. }")
}

@Test func anErrUnwrappedIsDroppedAsThePanicUnwinds() throws {
    let mutex = Mutex(Int32(6))
    let guarded = try mutex.lock().okValue
    Panics.unwinding(Panic("boom")) { () throws(Panic) in guarded.drop() }
    let failed = panicMessage { () throws(Panic) in
        _ = try mutex.lock().unwrap(PoisonError<MutexGuard<Int32>>.Debug.self) { (poisoned: PoisonError<MutexGuard<Int32>>) in
            #expect(Panics.panicking)
            poisoned.intoInner().drop()
        }
    }
    #expect(failed == "called `Result::unwrap()` on an `Err` value: PoisonError { .. }")
    guard case .err(.poisoned) = mutex.tryLock() else {
        Issue.record("the guard the unwrap gave up still holds the lock")
        return
    }
}
