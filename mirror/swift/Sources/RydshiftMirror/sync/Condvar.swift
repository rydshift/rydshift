extension Monitor {
    /// `wait`, for at most `duration`: whether it woke before that, as Rust's condition variable
    /// on Apple's platforms says, a wait it shortened to `u64::MAX` nanoseconds counting as woken.
    func wait(for duration: RustDuration) -> Swift.Bool {
        let longest = RustDuration(secs: 18_446_744_073, nanos: 709_551_615)
        let clamped = duration > longest
        let waited = clamped ? longest : duration
        let woken = wait(seconds: Swift.Int(clamping: waited.secs), nanoseconds: Swift.Int(waited.nanos))
        return woken || clamped
    }
}

/// `sync::Condvar`: threads wait on it, each giving up a mutex while it waits, until another
/// notifies it. A waiter holds the monitor's lock from before it gives up the mutex until the
/// system's wait gives the monitor up, so no notification made once the mutex is free is missed.
public final class Condvar: @unchecked Sendable {
    // `mutex` is read and written only with `monitor`'s lock held.
    let monitor = Monitor()
    /// The mutex it was first waited with: Rust's holds a condition variable to one (`verify`).
    var mutex: ObjectIdentifier?

    /// `Condvar::new`.
    public init() {}

    /// Rust's `verify`: a wait with another mutex than the first panics.
    func verify<T>(_ owner: Mutex<T>) throws(Panic) {
        let identity = ObjectIdentifier(owner)
        let other = monitor.locked { () -> Swift.Bool in
            guard let bound = mutex else {
                mutex = identity
                return false
            }
            return bound != identity
        }
        if other {
            try Panics.raise(
                "attempted to use a condition variable with two mutexes", at: StdLocations.current.library.condvarMixedMutexes)
        }
    }

    /// What `body` gives, `held` dropped as a panic of `body` unwinds: the guard a wait was handed,
    /// which it owns.
    static func dropping<T, Result>(_ held: MutexGuard<T>, _ body: () throws(Panic) -> Result) throws(Panic)
        -> Result
    {
        do {
            return try body()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in held.drop() }
            throw panic
        }
    }

    /// Gives up `held`'s lock, waits with `wait`, and takes the lock again.
    func waiting<T, Waited>(_ held: MutexGuard<T>, _ wait: () -> Waited) throws(Panic) -> Waited {
        try Condvar.dropping(held) { () throws(Panic) in try verify(held.owner) }
        monitor.lock()
        held.owner.unlockForWait()
        let waited = wait()
        monitor.unlock()
        held.owner.relockAfterWait()
        return waited
    }

    /// `Condvar::wait`: the guard, poisoned as its mutex is once the wait ends.
    public func wait<T>(_ held: MutexGuard<T>) throws(Panic)
        -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>>
    {
        try waiting(held) { monitor.wait() }
        return held.owner.isPoisoned ? .err(PoisonError(held)) : .ok(held)
    }

    /// `Condvar::wait_while`, of a value its condition is handed a `MutRef` of.
    public func waitWhile<T>(_ held: MutexGuard<T>, _ condition: (MutRef<T>) throws(Panic) -> Swift.Bool)
        throws(Panic) -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>>
    {
        try waitWhileJudged(held) { (current: MutexGuard<T>) throws(Panic) in try condition(current.place) }
    }

    /// `Condvar::wait_while`, of an object of the runtime's, which a `&mut` of is.
    public func waitWhileObject<T>(_ held: MutexGuard<T>, _ condition: (T) throws(Panic) -> Swift.Bool)
        throws(Panic) -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>>
    {
        try waitWhileJudged(held) { (current: MutexGuard<T>) throws(Panic) in try condition(current.value) }
    }

    func waitWhileJudged<T>(_ held: MutexGuard<T>, _ judge: (MutexGuard<T>) throws(Panic) -> Swift.Bool)
        throws(Panic) -> RustResult<MutexGuard<T>, PoisonError<MutexGuard<T>>>
    {
        var current = held
        while try Condvar.dropping(current, { () throws(Panic) in try judge(current) }) {
            switch try wait(current) {
            case .ok(let woken): current = woken
            case .err(let poisoned): return .err(poisoned)
            }
        }
        return .ok(current)
    }

    /// `Condvar::wait_timeout`: the guard, and whether the wait ended for the time it took.
    public func waitTimeout<T>(_ held: MutexGuard<T>, _ duration: RustDuration) throws(Panic)
        -> RustResult<(MutexGuard<T>, WaitTimeoutResult), PoisonError<(MutexGuard<T>, WaitTimeoutResult)>>
    {
        let woken = try waiting(held) { monitor.wait(for: duration) }
        let result = WaitTimeoutResult(timedOut: !woken)
        return held.owner.isPoisoned ? .err(PoisonError((held, result))) : .ok((held, result))
    }

    /// `Condvar::wait_timeout_ms`: whether the wait ended before its time.
    public func waitTimeoutMs<T>(_ held: MutexGuard<T>, _ millis: Swift.UInt32) throws(Panic)
        -> RustResult<(MutexGuard<T>, Swift.Bool), PoisonError<(MutexGuard<T>, Swift.Bool)>>
    {
        switch try waitTimeout(held, RustDuration.fromMillis(Swift.UInt64(millis))) {
        case .ok(let (woken, result)): return .ok((woken, !result.timedOut()))
        case .err(let poisoned):
            let (woken, result) = poisoned.intoInner()
            return .err(PoisonError((woken, !result.timedOut())))
        }
    }

    /// `Condvar::wait_timeout_while`, of a value its condition is handed a `MutRef` of.
    public func waitTimeoutWhile<T>(
        _ held: MutexGuard<T>, _ duration: RustDuration, _ condition: (MutRef<T>) throws(Panic) -> Swift.Bool
    ) throws(Panic)
        -> RustResult<(MutexGuard<T>, WaitTimeoutResult), PoisonError<(MutexGuard<T>, WaitTimeoutResult)>>
    {
        try waitTimeoutWhileJudged(held, duration) { (current: MutexGuard<T>) throws(Panic) in
            try condition(current.place)
        }
    }

    /// `Condvar::wait_timeout_while`, of an object of the runtime's, which a `&mut` of is.
    public func waitTimeoutWhileObject<T>(
        _ held: MutexGuard<T>, _ duration: RustDuration, _ condition: (T) throws(Panic) -> Swift.Bool
    ) throws(Panic)
        -> RustResult<(MutexGuard<T>, WaitTimeoutResult), PoisonError<(MutexGuard<T>, WaitTimeoutResult)>>
    {
        try waitTimeoutWhileJudged(held, duration) { (current: MutexGuard<T>) throws(Panic) in
            try condition(current.value)
        }
    }

    /// Rust's loop: the condition asked first, then a wait for what is left of `duration` since
    /// the loop began, until the condition fails or no time is left.
    func waitTimeoutWhileJudged<T>(
        _ held: MutexGuard<T>, _ duration: RustDuration, _ judge: (MutexGuard<T>) throws(Panic) -> Swift.Bool
    ) throws(Panic)
        -> RustResult<(MutexGuard<T>, WaitTimeoutResult), PoisonError<(MutexGuard<T>, WaitTimeoutResult)>>
    {
        let start = try Condvar.dropping(held, { () throws(Panic) in try Instant.now() })
        var current = held
        while true {
            let holds = try Condvar.dropping(current, { () throws(Panic) in try judge(current) })
            if !holds { return .ok((current, WaitTimeoutResult(timedOut: false))) }
            let elapsed = try Condvar.dropping(current, { () throws(Panic) in try start.elapsed() })
            guard let left = duration.checkedSub(elapsed) else {
                return .ok((current, WaitTimeoutResult(timedOut: true)))
            }
            switch try waitTimeout(current, left) {
            case .ok(let (woken, _)): current = woken
            case .err(let poisoned): return .err(poisoned)
            }
        }
    }

    /// `Condvar::notify_one`.
    public func notifyOne() {
        monitor.locked { monitor.notifyOne() }
    }

    /// `Condvar::notify_all`.
    public func notifyAll() {
        monitor.locked { monitor.notifyAll() }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Condvar

        public static func fmt(_ value: Condvar, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Condvar")).finishNonExhaustive()
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = Condvar

        public static func `default`() throws(Panic) -> Condvar { Condvar() }
    }
}

/// `sync::WaitTimeoutResult`: whether a timed wait ended for the time it took.
public struct WaitTimeoutResult: Equatable, Sendable {
    let timed: Swift.Bool

    init(timedOut: Swift.Bool) {
        timed = timedOut
    }

    /// `WaitTimeoutResult::timed_out`.
    public func timedOut() -> Swift.Bool { timed }

    /// Derived: `WaitTimeoutResult(true)`.
    public enum Debug: DebugWitness {
        public typealias Value = WaitTimeoutResult

        public static func fmt(_ value: WaitTimeoutResult, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("WaitTimeoutResult"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Boolean.Debug.fmt(value.timed, inner) }])
        }
    }

    public typealias Clone = Copied<WaitTimeoutResult>
    public typealias Copy = Copied<WaitTimeoutResult>
    public typealias PartialEq = Primitive<WaitTimeoutResult>
}
