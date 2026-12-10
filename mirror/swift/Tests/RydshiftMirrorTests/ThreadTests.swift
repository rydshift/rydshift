import Testing

@testable import RydshiftMirror

/// What the payload of a thread's panic is, as a join gives it: its text, and whether it is the
/// `&'static str` of a literal message.
private func joinedPayload<Element>(_ handle: JoinHandle<Element>) -> (text: Swift.String, literal: Swift.Bool)? {
    guard case .err(let payload) = handle.join() else { return nil }
    if let text = payload.value.downcastRef(TypeId.staticStr, Str.self) {
        return (Swift.String(decoding: Array(text.bytes), as: UTF8.self), true)
    }
    if let text = payload.value.downcastRef(TypeId.string, RustString.self) {
        return (Swift.String(decoding: text.bytes, as: UTF8.self), false)
    }
    return nil
}

@Test(.stdLocations) func aJoinGivesWhatTheThreadGave() throws {
    let handle = try Threads.spawn({ () throws(Panic) -> Int32 in 40 + 2 }, drop: nil)
    #expect(handle.join().okValue == 42)
}

@Test(.stdLocations) func aJoinGivesThePayloadOfThePanicThatEndedTheThread() throws {
    let formatted = try Threads.spawn(
        { () throws(Panic) -> Int32 in try Panics.raise("failed with \(3)", at: testPanicLocation) }, drop: nil)
    #expect(joinedPayload(formatted)?.text == "failed with 3")
    let literal = try Threads.spawn({ () throws(Panic) -> Int32 in try Panics.raise("failed", at: testPanicLocation) }, drop: nil)
    let payload = joinedPayload(literal)
    #expect(payload?.text == "failed")
    #expect(payload?.literal == true)
}

@Test(.stdLocations) func aFormattedPanicIsAStringPayload() throws {
    let handle = try Threads.spawn(
        { () throws(Panic) -> Int32 in try Panics.raise("value \(7)", at: testPanicLocation) }, drop: nil)
    #expect(joinedPayload(handle)?.literal == false)
}

@Test(.stdLocations) func threadsShareAMutexAndEachWaitsForIt() throws {
    let total = Mutex(Int32(0))
    var handles: [JoinHandle<()>] = []
    for _ in 0..<8 {
        handles.append(
            try Threads.spawn(
                { () throws(Panic) in
                    for _ in 0..<500 {
                        let guarded = try total.lock().okValue
                        guarded.place.value += 1
                        guarded.drop()
                    }
                }, drop: nil))
    }
    for handle in handles { _ = handle.join().okValue }
    #expect(total.intoInner().okValue == 4000)
}

@Test(.stdLocations) func aLockHeldWhenItsThreadPanickedIsPoisoned() throws {
    let lock = Mutex(Int32(10))
    let handle = try Threads.spawn(
        { () throws(Panic) in
            let guarded = try lock.lock().okValue
            guarded.place.value += 1
            do throws(Panic) {
                try Panics.raise("panicked holding the lock", at: testPanicLocation)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in guarded.drop() }
                throw panic
            }
        }, drop: nil)
    guard case .err = handle.join() else {
        Issue.record("a thread that panicked joined without its panic")
        return
    }
    #expect(lock.isPoisoned)
    guard case .err(let poisoned) = try lock.lock() else {
        Issue.record("a poisoned lock was locked without its error")
        return
    }
    #expect(poisoned.intoInner().value == 11)
    poisoned.intoInner().drop()
}

@Test(.stdLocations) func aScopeJoinsEveryThreadItStarted() throws {
    let counted = RustThreadTestCounter()
    let given = try Threads.scope(
        { (scope: ThreadScope) throws(Panic) -> Int32 in
            for _ in 0..<4 {
                _ = try scope.spawn(
                    { () throws(Panic) in
                        Threads.sleep(RustDuration.fromMillis(10))
                        counted.add()
                    }, drop: nil)
            }
            return 7
        }, drop: nil, at: testPanicLocation)
    #expect(given == 7)
    #expect(counted.total == 4)
}

@Test(.stdLocations) func aScopePanicsOnceItsThreadsEndWhereOnePanickedUnjoined() throws {
    let message = panicMessage { () throws(Panic) in
        _ = try Threads.scope(
            { (scope: ThreadScope) throws(Panic) -> Int32 in
                _ = try scope.spawn({ () throws(Panic) in try Panics.raise("inner", at: testPanicLocation) }, drop: nil)
                return 7
            }, drop: nil, at: testPanicLocation)
    }
    #expect(message == "a scoped thread panicked")
    let joined = try Threads.scope(
        { (scope: ThreadScope) throws(Panic) -> Swift.Bool in
            let handle = try scope.spawn({ () throws(Panic) in try Panics.raise("inner", at: testPanicLocation) }, drop: nil)
            guard case .err = handle.join() else { return false }
            return true
        }, drop: nil, at: testPanicLocation)
    #expect(joined)
}

@Test(.stdLocations) func aThreadIsNamedAsItWasBuiltAndHasAnIdOfItsOwn() throws {
    let caller = Threads.current().id
    let built = ThreadBuilder().name(RustString(Str("worker")))
    let spawned: RustResult<JoinHandle<(Swift.String?, ThreadId)>, IoError> = try built.spawn(
        { () throws(Panic) -> (Swift.String?, ThreadId) in
            let current = Threads.current()
            return (current.name.map { (name: Str) in Swift.String(decoding: Array(name.bytes), as: UTF8.self) }, current.id)
        }, drop: nil)
    let (name, id) = spawned.okValue.join().okValue
    #expect(name == "worker")
    #expect(id != caller)
    let unnamed = try Threads.spawn({ () throws(Panic) -> Swift.Bool in Threads.current().name == nil }, drop: nil)
    #expect(unnamed.join().okValue)
}

@Test(.stdLocations) func aNameWithANulPanicsAsTheThreadStarts() {
    let message = panicMessage { () throws(Panic) in
        let built = ThreadBuilder().name(RustString(bytes: [97, 0, 98]))
        let _: RustResult<JoinHandle<()>, IoError> = try built.spawn({ () throws(Panic) in }, drop: nil)
    }
    #expect(message == "thread name may not contain interior null bytes: NulError(1, [97, 0, 98])")
}

@Test(.stdLocations) func eachThreadHasItsOwnValueOfAKey() throws {
    let key = LocalKey<Cell<UInt32>>({ () throws(Panic) -> Cell<UInt32> in Cell(0) })
    try key.with { (cell: Cell<UInt32>) throws(Panic) in cell.set(cell.get() + 5) }
    let other = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            for _ in 0..<3 { try key.with { (cell: Cell<UInt32>) throws(Panic) in cell.set(cell.get() + 1) } }
            return try key.get()
        }, drop: nil)
    #expect(other.join().okValue == 3)
    #expect(try key.get() == 5)
}

@Test(.stdLocations) func aKeySetIsMadeWithoutItsInitializer() throws {
    let made = RustThreadTestCounter()
    let key = LocalKey<Cell<UInt32>>({ () throws(Panic) -> Cell<UInt32> in
        made.add()
        return Cell(1)
    })
    let handle = try Threads.spawn(
        { () throws(Panic) -> UInt32 in
            try key.set(9)
            return try key.get()
        }, drop: nil)
    #expect(handle.join().okValue == 9)
    #expect(made.total == 0)
}

@Test(.stdLocations) func anUnparkedThreadGoesOn() throws {
    let handle = try Threads.spawn({ () throws(Panic) -> Int32 in
        Threads.park()
        return 1
    }, drop: nil)
    Threads.sleep(RustDuration.fromMillis(20))
    handle.thread.unpark()
    #expect(handle.join().okValue == 1)
}

@Test(.stdLocations) func aSleepLastsAsLongAsItIsAsked() throws {
    let start = try Instant.now()
    Threads.sleep(RustDuration.fromMillis(30))
    #expect(try start.elapsed() >= RustDuration.fromMillis(30))
}

@Test(.stdLocations) func countsOfAnRcSharedByThreadsStayExact() throws {
    let shared = Rc(Int32(5))
    var handles: [JoinHandle<()>] = []
    for _ in 0..<8 {
        handles.append(
            try Threads.spawn(
                { () throws(Panic) in
                    for _ in 0..<1000 {
                        let cloned = try Rc<Int32>.Clone.clone(shared, at: testPanicLocation)
                        try cloned.release()
                    }
                }, drop: nil))
    }
    for handle in handles { _ = handle.join().okValue }
    #expect(Rc<Int32>.strongCount(shared) == 1)
}

@Test(.stdLocations) func aCaughtPanicGivesItsPayloadAndAResumedOneKeepsIt() {
    let caught = Panics.catchUnwind { () throws(Panic) -> Int32 in try Panics.raise("caught \(1)", at: testPanicLocation) }
    guard case .err(let payload) = caught else {
        Issue.record("a panic was not caught")
        return
    }
    let resumed = panicMessage { () throws(Panic) in try Panics.resumeUnwind(payload) }
    #expect(resumed == "caught 1")
    guard case .ok(let value) = Panics.catchUnwind({ () throws(Panic) -> Int32 in 3 }) else {
        Issue.record("a closure that returned was caught")
        return
    }
    #expect(value == 3)
}

@Test(.stdLocations) func aHookSeesThePanicsOfItsThreadByItsName() throws {
    let seen = RustThreadTestLog()
    let previous = try Panics.takeHook()
    try Panics.setHook(
        RydshiftMirror.Owning<PanicHookInfo, ()>(
            { (info: PanicHookInfo) throws(Panic) -> () in
                // Other tests panic on threads of their own meanwhile.
                guard let name = Threads.current().name,
                    Swift.String(decoding: Array(name.bytes), as: UTF8.self) == "hooked"
                else { return }
                let text = info.payloadAsStr.map { (text: Str) in Swift.String(decoding: Array(text.bytes), as: UTF8.self) }
                seen.add(text ?? "no text")
            }, drop: nil))
    let built = ThreadBuilder().name(RustString(Str("hooked")))
    let spawned: RustResult<JoinHandle<()>, IoError> = try built.spawn(
        { () throws(Panic) in try Panics.raise("seen by the hook", at: testPanicLocation) }, drop: nil)
    _ = spawned.okValue.join()
    try Panics.setHook(previous)
    #expect(seen.entries == ["seen by the hook"])
}

/// A count threads add to.
private final class RustThreadTestCounter: @unchecked Sendable {
    // Shared across threads safely: the count is read and written under the monitor.
    private let monitor = Monitor()
    private var count = 0

    func add() {
        monitor.locked { count += 1 }
    }

    var total: Int { monitor.locked { count } }
}

/// What a hook saw, in order.
private final class RustThreadTestLog: @unchecked Sendable {
    // Shared across threads safely: the entries are read and written under the monitor.
    private let monitor = Monitor()
    private var seen: [Swift.String] = []

    func add(_ entry: Swift.String) {
        monitor.locked { seen.append(entry) }
    }

    var entries: [Swift.String] { monitor.locked { seen } }
}
